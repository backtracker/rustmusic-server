//! Écart minimal entre deux appels à un service qui limite son débit.

use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

pub struct Throttle {
    interval: Duration,
    last_call: Mutex<Option<Instant>>,
}

impl Throttle {
    pub const fn new(interval: Duration) -> Self {
        Self { interval, last_call: Mutex::const_new(None) }
    }

    /// Attend son tour. Le verrou reste pris pendant l'attente : les appels se rangent en file.
    pub async fn wait(&self) {
        let mut last = self.last_call.lock().await;
        if let Some(previous) = *last {
            tokio::time::sleep_until(previous + self.interval).await;
        }
        *last = Some(Instant::now());
    }
}
