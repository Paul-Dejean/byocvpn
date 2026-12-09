use std::collections::VecDeque;

use tokio::time::{Duration, Instant};

use crate::tunnel::status::TunnelMetrics;

const RATE_HISTORY_LENGTH: usize = 10;
const MILLISECONDS_PER_SECOND: u128 = 1000;

#[derive(Debug)]
pub struct TunnelRateTracker {
    last_metrics: TunnelMetrics,
    last_sampled_at: Instant,
    upload_history: VecDeque<u64>,
    download_history: VecDeque<u64>,
}

impl TunnelRateTracker {
    pub fn new() -> Self {
        Self {
            last_metrics: TunnelMetrics::default(),
            last_sampled_at: Instant::now(),
            upload_history: VecDeque::with_capacity(RATE_HISTORY_LENGTH),
            download_history: VecDeque::with_capacity(RATE_HISTORY_LENGTH),
        }
    }

    pub fn sample(&mut self, current_metrics: TunnelMetrics) -> TunnelMetrics {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_sampled_at);

        let upload_rate_instant = calculate_instant_rate(
            current_metrics.bytes_sent,
            self.last_metrics.bytes_sent,
            elapsed,
        );
        let download_rate_instant = calculate_instant_rate(
            current_metrics.bytes_received,
            self.last_metrics.bytes_received,
            elapsed,
        );

        push_rate_sample(&mut self.upload_history, upload_rate_instant);
        push_rate_sample(&mut self.download_history, download_rate_instant);

        let snapshot = TunnelMetrics {
            bytes_sent: current_metrics.bytes_sent,
            bytes_received: current_metrics.bytes_received,
            packets_sent: current_metrics.packets_sent,
            packets_received: current_metrics.packets_received,
            upload_rate: calculate_average_rate(&self.upload_history),
            download_rate: calculate_average_rate(&self.download_history),
        };

        self.last_metrics = current_metrics;
        self.last_sampled_at = now;
        snapshot
    }
}

impl Default for TunnelRateTracker {
    fn default() -> Self {
        Self::new()
    }
}

fn calculate_instant_rate(current_bytes: u64, previous_bytes: u64, elapsed: Duration) -> u64 {
    let elapsed_milliseconds = elapsed.as_millis();
    if elapsed_milliseconds == 0 {
        return 0;
    }
    let transferred = u128::from(current_bytes.saturating_sub(previous_bytes));
    let bytes_per_second = transferred * MILLISECONDS_PER_SECOND / elapsed_milliseconds;
    u64::try_from(bytes_per_second).unwrap_or(u64::MAX)
}

fn push_rate_sample(history: &mut VecDeque<u64>, rate: u64) {
    history.push_back(rate);
    if history.len() > RATE_HISTORY_LENGTH {
        history.pop_front();
    }
}

fn calculate_average_rate(history: &VecDeque<u64>) -> u64 {
    if history.is_empty() {
        0
    } else {
        let sample_count = u64::try_from(history.len()).unwrap_or(u64::MAX);
        history.iter().sum::<u64>() / sample_count
    }
}
