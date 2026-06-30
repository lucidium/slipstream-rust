use crate::pacing::PacingBudgetSnapshot;
use tracing::debug;

use super::resolver::ResolverState;

const DEBUG_REPORT_INTERVAL_US: u64 = 1_000_000;

pub(crate) struct DebugMetrics {
    pub(crate) enabled: bool,
    pub(crate) last_report_at: u64,
    pub(crate) dns_responses: u64,
    pub(crate) zero_send_loops: u64,
    pub(crate) zero_send_with_streams: u64,
    pub(crate) enqueued_bytes: u64,
    pub(crate) send_packets: u64,
    pub(crate) send_bytes: u64,
    pub(crate) polls_sent: u64,
    pub(crate) udp_dns_queries_sent: u64,
    pub(crate) udp_dns_send_failures: u64,
    pub(crate) poll_requests: u64,
    pub(crate) poll_prepare_empty: u64,
    pub(crate) poll_udp_queries_sent: u64,
    pub(crate) data_udp_queries_sent: u64,
    pub(crate) pace_blocked: u64,
    pub(crate) inflight_blocked: u64,
    pub(crate) tokens_available: f64,
    pub(crate) recursive_inflight_expired: u64,
    pub(crate) recursive_inflight_max: u64,
    pub(crate) udp_rx: u64,
    pub(crate) dns_decode_ok: u64,
    pub(crate) dns_decode_fail: u64,
    pub(crate) dns_id_unknown: u64,
    pub(crate) dns_id_late: u64,
    pub(crate) picoquic_in: u64,
    pub(crate) picoquic_in_err: u64,
    pub(crate) last_enqueue_at: u64,
    pub(crate) last_report_dns: u64,
    pub(crate) last_report_zero: u64,
    pub(crate) last_report_zero_streams: u64,
    pub(crate) last_report_enqueued: u64,
    pub(crate) last_report_send_packets: u64,
    pub(crate) last_report_send_bytes: u64,
    pub(crate) last_report_polls: u64,
    pub(crate) last_report_udp_dns_queries_sent: u64,
    pub(crate) last_report_udp_dns_send_failures: u64,
    pub(crate) last_report_poll_requests: u64,
    pub(crate) last_report_poll_prepare_empty: u64,
    pub(crate) last_report_poll_udp_queries_sent: u64,
    pub(crate) last_report_data_udp_queries_sent: u64,
    pub(crate) last_report_pace_blocked: u64,
    pub(crate) last_report_inflight_blocked: u64,
    pub(crate) last_report_recursive_inflight_expired: u64,
    pub(crate) last_report_udp_rx: u64,
    pub(crate) last_report_dns_decode_ok: u64,
    pub(crate) last_report_dns_decode_fail: u64,
    pub(crate) last_report_dns_id_unknown: u64,
    pub(crate) last_report_dns_id_late: u64,
    pub(crate) last_report_picoquic_in: u64,
    pub(crate) last_report_picoquic_in_err: u64,
}

impl DebugMetrics {
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            enabled,
            last_report_at: 0,
            dns_responses: 0,
            zero_send_loops: 0,
            zero_send_with_streams: 0,
            enqueued_bytes: 0,
            send_packets: 0,
            send_bytes: 0,
            polls_sent: 0,
            udp_dns_queries_sent: 0,
            udp_dns_send_failures: 0,
            poll_requests: 0,
            poll_prepare_empty: 0,
            poll_udp_queries_sent: 0,
            data_udp_queries_sent: 0,
            pace_blocked: 0,
            inflight_blocked: 0,
            tokens_available: 0.0,
            recursive_inflight_expired: 0,
            recursive_inflight_max: 0,
            udp_rx: 0,
            dns_decode_ok: 0,
            dns_decode_fail: 0,
            dns_id_unknown: 0,
            dns_id_late: 0,
            picoquic_in: 0,
            picoquic_in_err: 0,
            last_enqueue_at: 0,
            last_report_dns: 0,
            last_report_zero: 0,
            last_report_zero_streams: 0,
            last_report_enqueued: 0,
            last_report_send_packets: 0,
            last_report_send_bytes: 0,
            last_report_polls: 0,
            last_report_udp_dns_queries_sent: 0,
            last_report_udp_dns_send_failures: 0,
            last_report_poll_requests: 0,
            last_report_poll_prepare_empty: 0,
            last_report_poll_udp_queries_sent: 0,
            last_report_data_udp_queries_sent: 0,
            last_report_pace_blocked: 0,
            last_report_inflight_blocked: 0,
            last_report_recursive_inflight_expired: 0,
            last_report_udp_rx: 0,
            last_report_dns_decode_ok: 0,
            last_report_dns_decode_fail: 0,
            last_report_dns_id_unknown: 0,
            last_report_dns_id_late: 0,
            last_report_picoquic_in: 0,
            last_report_picoquic_in_err: 0,
        }
    }
}

pub(crate) fn maybe_report_debug(
    resolver: &mut ResolverState,
    now: u64,
    streams_len: usize,
    pending_polls: usize,
    inflight_polls: usize,
    pacing_snapshot: Option<PacingBudgetSnapshot>,
) {
    let label = resolver.label();
    let debug = &mut resolver.debug;
    if !debug.enabled {
        return;
    }
    if debug.last_report_at == 0 {
        debug.last_report_at = now;
        return;
    }
    let elapsed = now.saturating_sub(debug.last_report_at);
    if elapsed < DEBUG_REPORT_INTERVAL_US {
        return;
    }
    let dns_delta = debug.dns_responses.saturating_sub(debug.last_report_dns);
    let zero_delta = debug.zero_send_loops.saturating_sub(debug.last_report_zero);
    let zero_stream_delta = debug
        .zero_send_with_streams
        .saturating_sub(debug.last_report_zero_streams);
    let enq_delta = debug
        .enqueued_bytes
        .saturating_sub(debug.last_report_enqueued);
    let send_pkt_delta = debug
        .send_packets
        .saturating_sub(debug.last_report_send_packets);
    let send_bytes_delta = debug
        .send_bytes
        .saturating_sub(debug.last_report_send_bytes);
    let polls_delta = debug.polls_sent.saturating_sub(debug.last_report_polls);
    let udp_dns_delta = debug
        .udp_dns_queries_sent
        .saturating_sub(debug.last_report_udp_dns_queries_sent);
    let udp_fail_delta = debug
        .udp_dns_send_failures
        .saturating_sub(debug.last_report_udp_dns_send_failures);
    let poll_req_delta = debug
        .poll_requests
        .saturating_sub(debug.last_report_poll_requests);
    let poll_empty_delta = debug
        .poll_prepare_empty
        .saturating_sub(debug.last_report_poll_prepare_empty);
    let poll_udp_delta = debug
        .poll_udp_queries_sent
        .saturating_sub(debug.last_report_poll_udp_queries_sent);
    let data_udp_delta = debug
        .data_udp_queries_sent
        .saturating_sub(debug.last_report_data_udp_queries_sent);
    let pace_blocked_delta = debug
        .pace_blocked
        .saturating_sub(debug.last_report_pace_blocked);
    let inflight_blocked_delta = debug
        .inflight_blocked
        .saturating_sub(debug.last_report_inflight_blocked);
    let recursive_inflight_expired_delta = debug
        .recursive_inflight_expired
        .saturating_sub(debug.last_report_recursive_inflight_expired);
    let udp_rx_delta = debug.udp_rx.saturating_sub(debug.last_report_udp_rx);
    let dns_decode_ok_delta = debug
        .dns_decode_ok
        .saturating_sub(debug.last_report_dns_decode_ok);
    let dns_decode_fail_delta = debug
        .dns_decode_fail
        .saturating_sub(debug.last_report_dns_decode_fail);
    let dns_id_unknown_delta = debug
        .dns_id_unknown
        .saturating_sub(debug.last_report_dns_id_unknown);
    let dns_id_late_delta = debug
        .dns_id_late
        .saturating_sub(debug.last_report_dns_id_late);
    let picoquic_in_delta = debug
        .picoquic_in
        .saturating_sub(debug.last_report_picoquic_in);
    let picoquic_in_err_delta = debug
        .picoquic_in_err
        .saturating_sub(debug.last_report_picoquic_in_err);
    let enqueue_ms = if debug.last_enqueue_at == 0 {
        0
    } else {
        now.saturating_sub(debug.last_enqueue_at) / 1_000
    };
    let pacing_summary = if let Some(snapshot) = pacing_snapshot {
        format!(
            " pacing_rate={} qps_target={:.2} target_inflight={} gain={:.2}",
            snapshot.pacing_rate, snapshot.qps, snapshot.target_inflight, snapshot.gain
        )
    } else {
        String::new()
    };
    let tokens_available = debug.tokens_available;
    let recursive_inflight_current = resolver.recursive_inflight_dns.len();
    let recursive_inflight_max = debug.recursive_inflight_max;
    debug!(
        "debug: {} dns+={} prepared_pkts+={} prepared_bytes+={} polls+={} udp_dns+={} udp_fail+={} poll_req+={} poll_empty+={} poll_udp+={} data_udp+={} pace_blocked+={} inflight_blocked+={} tokens_available={:.2} recursive_inflight={} recursive_inflight_max={} recursive_inflight_expired+={} udp_rx+={} dns_decode_ok+={} dns_decode_fail+={} dns_id_unknown+={} dns_id_late+={} picoquic_in+={} picoquic_in_err+={} zero_send+={} zero_send_streams+={} streams={} enqueued+={} last_enqueue_ms={} pending_polls={} inflight_polls={}{}",
        label,
        dns_delta,
        send_pkt_delta,
        send_bytes_delta,
        polls_delta,
        udp_dns_delta,
        udp_fail_delta,
        poll_req_delta,
        poll_empty_delta,
        poll_udp_delta,
        data_udp_delta,
        pace_blocked_delta,
        inflight_blocked_delta,
        tokens_available,
        recursive_inflight_current,
        recursive_inflight_max,
        recursive_inflight_expired_delta,
        udp_rx_delta,
        dns_decode_ok_delta,
        dns_decode_fail_delta,
        dns_id_unknown_delta,
        dns_id_late_delta,
        picoquic_in_delta,
        picoquic_in_err_delta,
        zero_delta,
        zero_stream_delta,
        streams_len,
        enq_delta,
        enqueue_ms,
        pending_polls,
        inflight_polls,
        pacing_summary
    );
    debug.last_report_at = now;
    debug.last_report_dns = debug.dns_responses;
    debug.last_report_zero = debug.zero_send_loops;
    debug.last_report_zero_streams = debug.zero_send_with_streams;
    debug.last_report_enqueued = debug.enqueued_bytes;
    debug.last_report_send_packets = debug.send_packets;
    debug.last_report_send_bytes = debug.send_bytes;
    debug.last_report_polls = debug.polls_sent;
    debug.last_report_udp_dns_queries_sent = debug.udp_dns_queries_sent;
    debug.last_report_udp_dns_send_failures = debug.udp_dns_send_failures;
    debug.last_report_poll_requests = debug.poll_requests;
    debug.last_report_poll_prepare_empty = debug.poll_prepare_empty;
    debug.last_report_poll_udp_queries_sent = debug.poll_udp_queries_sent;
    debug.last_report_data_udp_queries_sent = debug.data_udp_queries_sent;
    debug.last_report_pace_blocked = debug.pace_blocked;
    debug.last_report_inflight_blocked = debug.inflight_blocked;
    debug.last_report_recursive_inflight_expired = debug.recursive_inflight_expired;
    debug.last_report_udp_rx = debug.udp_rx;
    debug.last_report_dns_decode_ok = debug.dns_decode_ok;
    debug.last_report_dns_decode_fail = debug.dns_decode_fail;
    debug.last_report_dns_id_unknown = debug.dns_id_unknown;
    debug.last_report_dns_id_late = debug.dns_id_late;
    debug.last_report_picoquic_in = debug.picoquic_in;
    debug.last_report_picoquic_in_err = debug.picoquic_in_err;
}
