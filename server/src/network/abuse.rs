use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

pub const FLOOD_WINDOW: Duration = Duration::from_secs(1);
pub const FLOOD_MAX_COMMANDS: u32 = 20;
pub const CONN_WINDOW: Duration = Duration::from_secs(5);
pub const CONN_MAX_PER_IP: usize = 3;

pub struct RateWindow {
    start: Instant,
    count: u32,
}

impl Default for RateWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl RateWindow {
    pub fn new() -> Self {
        Self { start: Instant::now(), count: 0 }
    }

    pub fn hit(&mut self) -> u32 {
        if self.start.elapsed() >= FLOOD_WINDOW {
            self.start = Instant::now();
            self.count = 0;
        }
        self.count += 1;
        self.count
    }
}

pub fn track_connection(history: &mut HashMap<IpAddr, Vec<Instant>>, ip: IpAddr) -> usize {
    let now = Instant::now();
    // enleve les vieux timestamps et les IP qui n'en ont plus
    history.retain(|_, times| {
        times.retain(|t| now.duration_since(*t) < CONN_WINDOW);
        !times.is_empty()
    });
    let times = history.entry(ip).or_default();
    times.push(now);
    times.len()
}
