//! Process metrics for the dashboard (and, later, Prometheus).

use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// Monotonic counters updated on the hot path with relaxed atomics.
#[derive(Default)]
pub struct Metrics {
    pub bytes_from_servers: AtomicU64,
    pub bytes_to_servers: AtomicU64,
    pub bytes_from_clients: AtomicU64,
    pub bytes_to_clients: AtomicU64,
    pub messages_stored: AtomicU64,
    pub lines_from_servers: AtomicU64,
    pub reconnects: AtomicU64,
    pub client_logins: AtomicU64,
    pub failed_logins: AtomicU64,
    /// Last CPU sample: ticks, when it was taken, and the value it gave.
    cpu: Mutex<Option<(u64, std::time::Instant, Option<f64>)>>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Counters {
    pub bytes_from_servers: u64,
    pub bytes_to_servers: u64,
    pub bytes_from_clients: u64,
    pub bytes_to_clients: u64,
    pub messages_stored: u64,
    pub lines_from_servers: u64,
    pub reconnects: u64,
    pub client_logins: u64,
    pub failed_logins: u64,
}

impl Metrics {
    pub fn add(c: &AtomicU64, n: u64) {
        c.fetch_add(n, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> Counters {
        let g = |c: &AtomicU64| c.load(Ordering::Relaxed);
        Counters {
            bytes_from_servers: g(&self.bytes_from_servers),
            bytes_to_servers: g(&self.bytes_to_servers),
            bytes_from_clients: g(&self.bytes_from_clients),
            bytes_to_clients: g(&self.bytes_to_clients),
            messages_stored: g(&self.messages_stored),
            lines_from_servers: g(&self.lines_from_servers),
            reconnects: g(&self.reconnects),
            client_logins: g(&self.client_logins),
            failed_logins: g(&self.failed_logins),
        }
    }

    /// CPU usage of this process in percent of one core, measured over at
    /// least `CPU_WINDOW` (Linux only; `None` elsewhere or until the first
    /// window has passed). Several callers (one per open panel) share the
    /// same measurement: a call inside the window returns the last value
    /// instead of measuring a few milliseconds, which would read as 0.
    pub fn cpu_percent(&self) -> Option<f64> {
        self.cpu_percent_at(proc_cpu_ticks()?, std::time::Instant::now())
    }

    fn cpu_percent_at(&self, ticks: u64, now: std::time::Instant) -> Option<f64> {
        let mut last = self.cpu.lock().ok()?;
        match *last {
            Some((t0, i0, value)) => {
                let secs = now.saturating_duration_since(i0).as_secs_f64();
                if secs < CPU_WINDOW {
                    return value;
                }
                let v = (ticks.saturating_sub(t0) as f64 / clock_ticks()) / secs * 100.0;
                *last = Some((ticks, now, Some(v)));
                Some(v)
            }
            None => {
                *last = Some((ticks, now, None));
                None
            }
        }
    }
}

/// Shortest interval, in seconds, a CPU measurement covers.
const CPU_WINDOW: f64 = 1.5;

fn clock_ticks() -> f64 {
    // USER_HZ is 100 on every mainstream Linux configuration.
    100.0
}

fn proc_cpu_ticks() -> Option<u64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // Fields after the parenthesised command name; utime and stime are 14 and 15.
    let rest = &stat[stat.rfind(')')? + 2..];
    let f: Vec<&str> = rest.split_whitespace().collect();
    let utime: u64 = f.get(11)?.parse().ok()?;
    let stime: u64 = f.get(12)?.parse().ok()?;
    Some(utime + stime)
}

/// Resident memory of this process in bytes (Linux only).
///
/// Read from `VmRSS` in /proc/self/status, which the kernel gives in KiB
/// whatever the page size (ARM machines such as the Raspberry Pi 5 use
/// 16 KiB pages, so pages × 4096 would be wrong there).
pub fn rss_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    parse_vm_rss(&status)
}

fn parse_vm_rss(status: &str) -> Option<u64> {
    let line = status.lines().find(|l| l.starts_with("VmRSS:"))?;
    let kib: u64 = line["VmRSS:".len()..]
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(kib * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_and_process_figures() {
        let m = Metrics::default();
        Metrics::add(&m.messages_stored, 3);
        assert_eq!(m.snapshot().messages_stored, 3);
        if cfg!(target_os = "linux") {
            assert!(rss_bytes().unwrap() > 0);
            assert!(m.cpu_percent().is_none(), "first sample has no baseline");
        }
    }

    #[test]
    fn cpu_is_shared_between_callers_and_measured_over_a_window() {
        let m = Metrics::default();
        let t0 = std::time::Instant::now();
        let at = |s: f64| t0 + std::time::Duration::from_secs_f64(s);
        assert_eq!(m.cpu_percent_at(1000, t0), None, "no baseline yet");
        // A second panel asking right away gets no fake 0.
        assert_eq!(m.cpu_percent_at(1000, at(0.01)), None);
        // 50 ticks (0.5 s of CPU) in 2 s = 25 %.
        let v = m.cpu_percent_at(1050, at(2.0)).unwrap();
        assert!((v - 25.0).abs() < 1e-9, "{v}");
        // Another caller inside the window shares that value.
        assert_eq!(m.cpu_percent_at(1050, at(2.1)), Some(v));
        // The next window measures again: 100 ticks in 2 s = 50 %.
        let v2 = m.cpu_percent_at(1150, at(4.0)).unwrap();
        assert!((v2 - 50.0).abs() < 1e-9, "{v2}");
    }

    #[test]
    fn rss_comes_from_vm_rss_in_kib() {
        let s = "Name:\txbncd\nVmPeak:\t  99999 kB\nVmRSS:\t   12345 kB\nThreads:\t4\n";
        assert_eq!(parse_vm_rss(s), Some(12345 * 1024));
        assert_eq!(parse_vm_rss("Name:\tx\n"), None);
        if cfg!(target_os = "linux") {
            assert!(rss_bytes().unwrap() > 1024 * 1024);
        }
    }
}
