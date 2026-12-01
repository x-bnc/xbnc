//! Raw IRC traffic of a network, captured on demand for diagnosis: what xBNC
//! sends to the server and receives from it, with passwords hidden.
//! Nothing is kept unless someone starts a capture, and it stops by itself.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Lines kept per capture (the oldest go first).
const MAX_LINES: usize = 2000;
/// Longest capture.
pub const MAX_MINUTES: u64 = 30;

#[derive(Debug, Clone, serde::Serialize)]
pub struct RawLine {
    pub seq: u64,
    pub ts: i64,
    /// "in" from the server, "out" to the server.
    pub dir: &'static str,
    pub line: String,
}

struct Capture {
    until: Instant,
    next: u64,
    lines: VecDeque<RawLine>,
}

#[derive(Default)]
pub struct RawLog {
    /// Fast path: no capture anywhere (the usual case) costs one atomic read.
    any: AtomicBool,
    caps: Mutex<HashMap<i64, Capture>>,
}

impl RawLog {
    pub fn start(&self, network_id: i64, minutes: u64) {
        let mut c = self.caps.lock().unwrap_or_else(|e| e.into_inner());
        let until = Instant::now() + Duration::from_secs(minutes.clamp(1, MAX_MINUTES) * 60);
        c.entry(network_id)
            .and_modify(|x| x.until = until)
            .or_insert(Capture {
                until,
                next: 1,
                lines: VecDeque::new(),
            });
        self.any.store(true, Ordering::Relaxed);
    }

    pub fn stop(&self, network_id: i64) {
        let mut c = self.caps.lock().unwrap_or_else(|e| e.into_inner());
        c.remove(&network_id);
        self.any.store(!c.is_empty(), Ordering::Relaxed);
    }

    /// Records a line if the network is being captured.
    pub fn record(&self, network_id: i64, dir: &'static str, line: &str) {
        if !self.any.load(Ordering::Relaxed) {
            return;
        }
        let mut c = self.caps.lock().unwrap_or_else(|e| e.into_inner());
        let Some(cap) = c.get_mut(&network_id) else {
            return;
        };
        if cap.until <= Instant::now() {
            // Expired: keep what was captured, record nothing more.
            return;
        }
        let seq = cap.next;
        cap.next += 1;
        if cap.lines.len() >= MAX_LINES {
            cap.lines.pop_front();
        }
        cap.lines.push_back(RawLine {
            seq,
            ts: crate::db::now_ms(),
            dir,
            line: crate::auth::redact_line(line),
        });
    }

    /// Lines after `since`, and the seconds left (0: stopped or expired).
    pub fn read(&self, network_id: i64, since: u64) -> (Vec<RawLine>, u64) {
        let c = self.caps.lock().unwrap_or_else(|e| e.into_inner());
        match c.get(&network_id) {
            Some(cap) => (
                cap.lines
                    .iter()
                    .filter(|l| l.seq > since)
                    .cloned()
                    .collect(),
                cap.until
                    .saturating_duration_since(Instant::now())
                    .as_secs(),
            ),
            None => (Vec::new(), 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_on_demand_with_passwords_hidden() {
        let r = RawLog::default();
        r.record(1, "out", "NICK alice");
        assert!(r.read(1, 0).0.is_empty(), "nothing without a capture");
        r.start(1, 10);
        r.record(1, "out", "PASS hunter2");
        r.record(1, "out", "PRIVMSG NickServ :IDENTIFY alice hunter2");
        r.record(1, "in", ":srv 001 alice :Welcome");
        r.record(2, "in", ":srv 001 bob :other network");
        let (lines, left) = r.read(1, 0);
        assert_eq!(lines.len(), 3);
        assert!(left > 500);
        assert!(
            lines.iter().all(|l| !l.line.contains("hunter2")),
            "{lines:?}"
        );
        assert_eq!(lines[2].dir, "in");
        assert_eq!(r.read(1, lines[1].seq).0.len(), 1, "only newer lines");
        assert!(r.read(2, 0).0.is_empty());
        for i in 0..2100 {
            r.record(1, "in", &format!(":srv NOTICE alice :{i}"));
        }
        assert_eq!(r.read(1, 0).0.len(), MAX_LINES);
        r.stop(1);
        let (lines, left) = r.read(1, 0);
        assert!(lines.is_empty() && left == 0);
    }
}
