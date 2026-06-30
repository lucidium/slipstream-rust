use crate::error::ClientError;
use slipstream_core::net::is_transient_udp_error;
use slipstream_dns::{build_qname_with_nonce, encode_query, QueryParams, CLASS_IN, RR_TXT};
use slipstream_ffi::picoquic::{
    picoquic_cnx_t, picoquic_current_time, picoquic_prepare_packet_ex, slipstream_request_poll,
};
use slipstream_ffi::{ClientConfig, ResolverMode};
use std::collections::HashMap;
use tokio::net::UdpSocket as TokioUdpSocket;

use super::path::refresh_resolver_path;
use super::resolver::{
    sockaddr_storage_to_socket_addr, PeerAddrMode, RecursiveDnsPacketKind, RecursiveInflightDns,
    ResolverState,
};
use tracing::{debug, warn};

const AUTHORITATIVE_POLL_TIMEOUT_US: u64 = 5_000_000;
pub(crate) const RECURSIVE_DNS_QUERY_TIMEOUT_US: u64 = 5_000_000;

pub(crate) fn expire_inflight_polls(inflight_poll_ids: &mut HashMap<u16, u64>, now: u64) {
    if inflight_poll_ids.is_empty() {
        return;
    }
    let expire_before = now.saturating_sub(AUTHORITATIVE_POLL_TIMEOUT_US);
    let mut expired = Vec::new();
    for (id, sent_at) in inflight_poll_ids.iter() {
        if *sent_at <= expire_before {
            expired.push(*id);
        }
    }
    for id in expired {
        inflight_poll_ids.remove(&id);
    }
}

pub(crate) fn expire_recursive_inflight_dns(resolver: &mut ResolverState, now: u64) {
    if resolver.recursive_inflight_dns.is_empty() {
        return;
    }
    let expire_before = now.saturating_sub(RECURSIVE_DNS_QUERY_TIMEOUT_US);
    let mut expired = Vec::new();
    for (id, entry) in resolver.recursive_inflight_dns.iter() {
        if entry.sent_at_us <= expire_before {
            expired.push(*id);
        }
    }
    for id in expired {
        resolver.recursive_inflight_dns.remove(&id);
        resolver.recursive_expired_dns_ids.insert(id);
        resolver.debug.recursive_inflight_expired =
            resolver.debug.recursive_inflight_expired.saturating_add(1);
    }
    if resolver.recursive_expired_dns_ids.len() > 4096 {
        resolver.recursive_expired_dns_ids.clear();
    }
}

pub(crate) fn recursive_dns_budget_available(resolver: &mut ResolverState, now: u64) -> bool {
    if resolver.mode != ResolverMode::Recursive {
        return true;
    }
    if let Some(max_inflight) = resolver.recursive_max_inflight {
        if resolver.recursive_inflight_dns.len() >= max_inflight {
            resolver.debug.inflight_blocked = resolver.debug.inflight_blocked.saturating_add(1);
            return false;
        }
    }
    if let Some(pacer) = resolver.recursive_pacer.as_mut() {
        let tokens = pacer.tokens_available(now);
        resolver.debug.tokens_available = tokens;
        if tokens < 1.0 {
            resolver.debug.pace_blocked = resolver.debug.pace_blocked.saturating_add(1);
            return false;
        }
    }
    true
}

pub(crate) fn record_recursive_dns_sent(
    resolver: &mut ResolverState,
    dns_id: u16,
    now: u64,
    kind: RecursiveDnsPacketKind,
) {
    if resolver.mode != ResolverMode::Recursive {
        return;
    }
    if let Some(pacer) = resolver.recursive_pacer.as_mut() {
        if !pacer.try_take(now) {
            resolver.debug.pace_blocked = resolver.debug.pace_blocked.saturating_add(1);
            resolver.debug.tokens_available = pacer.tokens_available(now);
            return;
        }
        resolver.debug.tokens_available = pacer.tokens_available(now);
    }
    resolver.recursive_inflight_dns.insert(
        dns_id,
        RecursiveInflightDns {
            sent_at_us: now,
            kind,
        },
    );
    resolver.debug.recursive_inflight_max = resolver
        .debug
        .recursive_inflight_max
        .max(resolver.recursive_inflight_dns.len() as u64);
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn send_poll_queries(
    cnx: *mut picoquic_cnx_t,
    udp: &TokioUdpSocket,
    config: &ClientConfig<'_>,
    local_addr_storage: &mut slipstream_ffi::SockaddrStorage,
    dns_id: &mut u16,
    resolver: &mut ResolverState,
    peer_addr_mode: PeerAddrMode,
    remaining: &mut usize,
    send_buf: &mut [u8],
) -> Result<(), ClientError> {
    if !refresh_resolver_path(cnx, resolver) {
        return Ok(());
    }
    let mut remaining_count = *remaining;
    *remaining = 0;

    while remaining_count > 0 {
        let current_time = unsafe { picoquic_current_time() };
        if !recursive_dns_budget_available(resolver, current_time) {
            *remaining = remaining_count;
            break;
        }
        unsafe {
            slipstream_request_poll(cnx);
        }
        resolver.debug.poll_requests = resolver.debug.poll_requests.saturating_add(1);

        let mut send_length: libc::size_t = 0;
        let mut addr_to: slipstream_ffi::SockaddrStorage = unsafe { std::mem::zeroed() };
        let mut addr_from: slipstream_ffi::SockaddrStorage = unsafe { std::mem::zeroed() };
        let mut if_index: libc::c_int = 0;
        let ret = unsafe {
            picoquic_prepare_packet_ex(
                cnx,
                resolver.path_id,
                current_time,
                send_buf.as_mut_ptr(),
                send_buf.len(),
                &mut send_length,
                &mut addr_to,
                &mut addr_from,
                &mut if_index,
                std::ptr::null_mut(),
            )
        };
        if ret < 0 {
            return Err(ClientError::new("Failed preparing poll packet"));
        }
        if send_length == 0 || addr_to.ss_family == 0 {
            resolver.debug.poll_prepare_empty = resolver.debug.poll_prepare_empty.saturating_add(1);
            if resolver.debug.enabled {
                debug!(
                    "poll prepare produced no DNS packet: {} remaining={} send_length={} addr_family={}",
                    resolver.label(),
                    remaining_count,
                    send_length,
                    addr_to.ss_family
                );
            }
            *remaining = remaining_count;
            break;
        }

        remaining_count -= 1;
        *local_addr_storage = addr_from;
        resolver.local_addr_storage = Some(unsafe { std::ptr::read(local_addr_storage) });
        resolver.debug.send_packets = resolver.debug.send_packets.saturating_add(1);
        resolver.debug.send_bytes = resolver.debug.send_bytes.saturating_add(send_length as u64);
        resolver.debug.polls_sent = resolver.debug.polls_sent.saturating_add(1);

        let poll_id = *dns_id;
        let qname = match build_qname_with_nonce(&send_buf[..send_length], config.domain, poll_id) {
            Ok(qname) => qname,
            Err(err) if err.to_string().contains("payload too large") => {
                warn!(
                    "Dropping oversized poll packet for DNS query transport: packet_len={} domain={}",
                    send_length,
                    config.domain
                );
                resolver.debug.udp_dns_send_failures =
                    resolver.debug.udp_dns_send_failures.saturating_add(1);
                continue;
            }
            Err(err) => return Err(ClientError::new(err.to_string())),
        };
        let params = QueryParams {
            id: poll_id,
            qname: &qname,
            qtype: RR_TXT,
            qclass: CLASS_IN,
            rd: true,
            cd: false,
            qdcount: 1,
            is_query: true,
        };
        *dns_id = dns_id.wrapping_add(1);
        let packet = encode_query(&params).map_err(|err| ClientError::new(err.to_string()))?;

        let dest = sockaddr_storage_to_socket_addr(&addr_to)?;
        let dest = peer_addr_mode.canonicalize(dest);
        if let Err(err) = udp.send_to(&packet, dest).await {
            resolver.debug.udp_dns_send_failures =
                resolver.debug.udp_dns_send_failures.saturating_add(1);
            if is_transient_udp_error(&err) {
                remaining_count = remaining_count.saturating_add(1);
                *remaining = remaining_count;
                break;
            }
            return Err(ClientError::new(err.to_string()));
        }
        resolver.debug.udp_dns_queries_sent = resolver.debug.udp_dns_queries_sent.saturating_add(1);
        resolver.debug.poll_udp_queries_sent =
            resolver.debug.poll_udp_queries_sent.saturating_add(1);
        record_recursive_dns_sent(
            resolver,
            poll_id,
            current_time,
            RecursiveDnsPacketKind::Poll,
        );
        if resolver.debug.enabled {
            debug!(
                "poll DNS query sent: {} dns_id={} bytes={} dest={} remaining_after={}",
                resolver.label(),
                poll_id,
                packet.len(),
                dest,
                remaining_count
            );
        }
        if resolver.mode == ResolverMode::Authoritative {
            resolver.inflight_poll_ids.insert(poll_id, current_time);
        }
    }

    Ok(())
}
