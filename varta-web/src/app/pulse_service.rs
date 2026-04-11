use std::time::{Duration, Instant};

use tokio::time::MissedTickBehavior;
use tokio_util::sync::CancellationToken;

use crate::app::pulse_buffer::PulseBuffer;
use crate::app::state_keeper::StateHandle;

pub struct PulseService {
    buffer: PulseBuffer,
    state: StateHandle,
    interval: Duration,
    cancel: CancellationToken,
}

impl PulseService {
    pub fn new(
        buffer: PulseBuffer,
        state: StateHandle,
        interval: Duration,
        cancel: CancellationToken,
    ) -> Self {
        Self {
            buffer,
            state,
            interval,
            cancel,
        }
    }

    pub fn spawn(self) {
        tokio::spawn(self.run());
    }

    async fn run(self) {
        let mut ticker = tokio::time::interval(self.interval);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => {
                    // final drain before exit to minimize data loss on shutdown
                    let batch = self.buffer.drain();
                    if !batch.is_empty() {
                        let _ = self.state.apply_pulse_tick(batch).await;
                    }
                    tracing::info!("pulse service shut down");
                    break;
                }
                _ = ticker.tick() => {
                    let batch = self.buffer.drain();
                    if batch.is_empty() {
                        continue;
                    }
                    let n = batch.len();
                    tracing::debug!(n, "pulse tick draining");
                    let start = Instant::now();
                    if let Err(e) = self.state.apply_pulse_tick(batch).await {
                        tracing::error!("pulse tick failed: {e}");
                    }
                    let elapsed = start.elapsed();
                    if elapsed > Duration::from_millis(50) {
                        tracing::warn!(tick_ms = elapsed.as_millis(), n, "slow pulse tick");
                    }
                }
            }
        }
    }
}
