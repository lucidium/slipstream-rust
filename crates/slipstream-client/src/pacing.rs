use slipstream_ffi::picoquic::picoquic_path_quality_t;

// Pacing gain tuning for the poll-based pacing loop.
const PACING_GAIN_BASE: f64 = 1.0;
const PACING_GAIN_PROBE: f64 = 1.25;
const PACING_GAIN_EPSILON: f64 = 0.05;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PacingBudgetSnapshot {
    pub(crate) pacing_rate: u64,
    pub(crate) qps: f64,
    pub(crate) gain: f64,
    pub(crate) target_inflight: usize,
}

pub(crate) struct PacingPollBudget {
    payload_bytes: f64,
    mtu: u32,
    last_pacing_rate: u64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RecursiveDnsPacer {
    max_qps: f64,
    burst: usize,
    tokens: f64,
    last_refill_at: u64,
}

impl RecursiveDnsPacer {
    pub(crate) fn new(max_qps: f64, burst: usize, now: u64) -> Self {
        debug_assert!(max_qps.is_finite() && max_qps > 0.0);
        debug_assert!(burst > 0);
        Self {
            max_qps,
            burst,
            tokens: burst as f64,
            last_refill_at: now,
        }
    }

    pub(crate) fn try_take(&mut self, now: u64) -> bool {
        self.refill(now);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    pub(crate) fn tokens_available(&mut self, now: u64) -> f64 {
        self.refill(now);
        self.tokens
    }

    pub(crate) fn max_qps(&self) -> f64 {
        self.max_qps
    }

    pub(crate) fn burst(&self) -> usize {
        self.burst
    }

    fn refill(&mut self, now: u64) {
        if now <= self.last_refill_at {
            return;
        }
        let elapsed_seconds = now.saturating_sub(self.last_refill_at) as f64 / 1_000_000.0;
        self.tokens = (self.tokens + elapsed_seconds * self.max_qps).min(self.burst as f64);
        self.last_refill_at = now;
    }
}

impl PacingPollBudget {
    pub(crate) fn new(mtu: u32) -> Self {
        debug_assert!(mtu > 0, "PacingPollBudget::new expects MTU > 0");
        Self {
            payload_bytes: mtu.max(1) as f64,
            mtu,
            last_pacing_rate: 0,
        }
    }

    pub(crate) fn target_inflight(
        &mut self,
        quality: &picoquic_path_quality_t,
        rtt_proxy_us: u64,
    ) -> PacingBudgetSnapshot {
        let pacing_rate = quality.pacing_rate;
        let rtt_seconds = (self.derive_rtt_us(quality.rtt, rtt_proxy_us) as f64) / 1_000_000.0;
        if pacing_rate == 0 {
            let target_inflight = cwnd_target_polls(quality.cwin, self.mtu);
            let qps = target_inflight as f64 / rtt_seconds;
            self.last_pacing_rate = 0;
            return PacingBudgetSnapshot {
                pacing_rate,
                qps,
                gain: PACING_GAIN_BASE,
                target_inflight,
            };
        }

        let gain = self.next_gain(pacing_rate);
        let qps = (pacing_rate as f64 / self.payload_bytes) * gain;
        let target_inflight = (qps * rtt_seconds).ceil().min(usize::MAX as f64) as usize;

        PacingBudgetSnapshot {
            pacing_rate,
            qps,
            gain,
            target_inflight,
        }
    }

    fn derive_rtt_us(&self, rtt_us: u64, rtt_proxy_us: u64) -> u64 {
        let candidate = if rtt_us > 0 { rtt_us } else { rtt_proxy_us };
        // Clamp to 1us to avoid divide-by-zero when RTT is unknown.
        candidate.max(1)
    }

    fn next_gain(&mut self, pacing_rate: u64) -> f64 {
        let gain =
            if pacing_rate as f64 > (self.last_pacing_rate as f64) * (1.0 + PACING_GAIN_EPSILON) {
                PACING_GAIN_PROBE
            } else {
                PACING_GAIN_BASE
            };
        self.last_pacing_rate = pacing_rate;
        gain
    }
}

pub(crate) fn cwnd_target_polls(cwin: u64, mtu: u32) -> usize {
    debug_assert!(mtu > 0, "mtu must be > 0");
    let mtu = mtu as u64;
    if mtu == 0 {
        return 0;
    }
    let target = cwin.saturating_add(mtu - 1) / mtu;
    usize::try_from(target).unwrap_or(usize::MAX)
}

pub(crate) fn inflight_packet_estimate(bytes_in_transit: u64, mtu: u32) -> usize {
    debug_assert!(mtu > 0, "mtu must be > 0");
    let mtu = mtu as u64;
    if mtu == 0 {
        return 0;
    }
    let packets = bytes_in_transit.saturating_add(mtu - 1) / mtu;
    if packets > usize::MAX as u64 {
        usize::MAX
    } else {
        packets as usize
    }
}
