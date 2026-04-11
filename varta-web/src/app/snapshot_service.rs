use std::time::Duration;

use chrono::Utc;
use tracing::{error, info};
use varta_domain::ports::snapshot_store::SnapshotStore;

use crate::app::state_keeper::StateHandle;

pub struct SnapshotService {
    store: Box<dyn SnapshotStore>,
    state_handle: StateHandle,
    interval_secs: u64,
    max_age_secs: u64,
}

impl SnapshotService {
    pub fn new(
        store: Box<dyn SnapshotStore>,
        state_handle: StateHandle,
        interval_secs: u64,
        max_age_secs: u64,
    ) -> Self {
        Self {
            store,
            state_handle,
            interval_secs,
            max_age_secs,
        }
    }

    pub fn spawn(self) {
        tokio::spawn(self.run());
    }

    async fn run(self) {
        self.restore().await;
        let mut interval = tokio::time::interval(Duration::from_secs(self.interval_secs));
        // the first tick is immediat, let's skip
        interval.tick().await;
        loop {
            interval.tick().await;
            match self.state_handle.get_snapshot().await {
                Ok(instant) => {
                    if let Err(e) = self.store.save(&instant).await {
                        error!("SnapshotService: failed to save snapshot: {e}");
                    }
                }
                Err(e) => error!("SnapshotService: failed to read snapshot: {e}"),
            }
        }
    }

    async fn restore(&self) {
        match self.store.load().await {
            Ok(mut instant) => {
                let cutoff = Utc::now() - chrono::Duration::seconds(self.max_age_secs as i64);
                instant.purge_stale(cutoff);
                if let Err(e) = self.state_handle.restore_instant(instant).await {
                    error!("SnapshotService: failed to push restored instant: {e}");
                } else {
                    info!("SnapshotService: snapshot restored");
                }
            }
            Err(e) => error!("SnapshotService: failed to load snapshot: {e}"),
        }
    }
}
