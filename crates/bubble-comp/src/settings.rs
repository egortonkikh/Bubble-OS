//! Settings — widgets and logic for Bubble Comp configuration UI.
//!
//! Provides the Settings window with system information and a live
//! CPU load graph reading from /proc/stat at ~1 Hz with a ~60 second window.

use std::time::{Duration, Instant};
use std::fs::File;
use std::io::BufRead;

// --- CPU stat types ---

/// Collected CPU statistics from /proc/stat (overall only).
#[derive(Debug, Clone)]
pub struct CpuStats {
    /// Total CPU time across all cores.
    pub total: u64,
    /// Idle CPU time across all cores.
    pub idle: u64,
}

/// Current CPU usage snapshot.
#[derive(Debug, Clone)]
pub struct CpuUsage {
    /// Overall CPU usage percentage (0.0 - 100.0).
    pub overall: f32,
    /// Timestamp when this data was collected.
    pub timestamp: Instant,
}

/// A moving window of CPU usage history (~60 second window at ~1 Hz).
#[derive(Debug, Clone)]
pub struct CpuHistory {
    /// History entries (usage%, timestamp).
    pub history: Vec<(f32, Instant)>,
    /// Maximum number of entries to keep (approx 60 seconds at 1 Hz).
    max_entries: usize,
}

impl CpuHistory {
    /// Create a new history buffer with capacity for `max_entries` samples.
    pub fn new(max_seconds: usize, hz: usize) -> Self {
        let max_entries = max_seconds * hz;
        Self {
            history: Vec::with_capacity(max_entries),
            max_entries,
        }
    }

    /// Add a new usage sample.
    pub fn add_sample(&mut self, usage: f32, at: Instant) {
        self.history.push((usage, at));
        // Keep only the most recent max_entries
        while self.history.len() > self.max_entries {
            self.history.remove(0);
        }
    }

    /// Get the most recent usage sample, or None if empty.
    pub fn latest(&self) -> Option<f32> {
        self.history.last().map(|(usage, _)| *usage)
    }

    /// Get all samples in the window.
    pub fn samples(&self) -> &[(f32, Instant)] {
        &self.history
    }

    /// Number of samples currently stored.
    pub fn count(&self) -> usize {
        self.history.len()
    }
}

/// Read current overall CPU stats from /proc/stat.
pub fn read_cpu_stats() -> CpuStats {
    let file = File::open("/proc/stat").expect("Failed to open /proc/stat");
    let reader = std::io::BufReader::new(file);

    // Read the first line (overall cpu stats: cpu  user nice system idle ...)
    if let Some(Ok(line)) = reader.lines().next() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 5 {
            // parts[0] = "cpu", parts[1..5] = user nice system idle
            let user: u64 = parts[1].parse().unwrap_or(0);
            let nice: u64 = parts[2].parse().unwrap_or(0);
            let system: u64 = parts[3].parse().unwrap_or(0);
            let idle: u64 = parts[4].parse().unwrap_or(0);

            let total = user + nice + system + idle;

            return CpuStats { total, idle };
        }
    }

    CpuStats { total: 0, idle: 0 }
}

/// Compute CPU usage percentage from two snapshots.
///
/// overall_pct = 100 * (1 - idle_delta / total_delta)
pub fn compute_cpu_usage(prev: &CpuStats, curr: &CpuStats) -> f32 {
    let total_diff = curr.total.saturating_sub(prev.total);
    let idle_diff = curr.idle.saturating_sub(prev.idle);

    if total_diff > 0 {
        ((100.0 - (idle_diff as f64 / total_diff as f64) * 100.0).max(0.0).min(100.0)) as f32
    } else {
        0.0
    }
}

/// Global CPU state manager - tracks history and provides throttled access.
///
/// This struct holds the previous stats snapshot and a history window,
/// and provides a method to compute and collect new usage samples
/// throttled to approximately 1 Hz. The caller is responsible for
/// creating and updating this state (e.g., in the Settings UI event loop).
pub struct CpuState {
    /// Previous stats snapshot, for computing deltas.
    prev_stats: Option<CpuStats>,
    /// Moving window of CPU usage history.
    history: CpuHistory,
    /// Instant of last sample, for ~1 Hz throttling.
    last_sample: Instant,
}

impl CpuState {
    /// Create a new CpuState, seeded with initial stats.
    pub fn new() -> Self {
        let initial = read_cpu_stats();
        Self {
            prev_stats: Some(initial),
            history: CpuHistory::new(60, 1), // 60s window at 1 Hz
            last_sample: Instant::now(),
        }
    }

    /// Try to read new CPU usage and add to history.
    /// Throttled to ~1 Hz (1000 ms).
    /// Returns `(overall_usage_pct, history_len)` if a new sample was added, None if too soon.
    pub fn try_update(&mut self) -> Option<(f32, usize)> {
        let now = Instant::now();
        if now.duration_since(self.last_sample) < Duration::from_millis(1000) {
            // Too soon - don't update
            return None;
        }

        // Read current stats
        let curr = read_cpu_stats();

        // Compute usage from prev -> curr
        let usage = compute_cpu_usage(self.prev_stats.as_ref().unwrap(), &curr);

        // Update history
        self.history.add_sample(usage, now);

        // Update prev_stats and last_sample for next iteration
        self.prev_stats = Some(curr);
        self.last_sample = now;

        // Return usage and current history length
        Some((usage, self.history.count()))
    }
}

// --- Convenience functions (caller manages CpuState instance) ---

/// Read raw CPU stats from /proc/stat.
pub fn fetch_cpu_stats() -> CpuStats {
    read_cpu_stats()
}

/// Compute CPU usage percentage from two CpuStats snapshots.
pub fn usage_from_snapshots(prev: &CpuStats, curr: &CpuStats) -> f32 {
    compute_cpu_usage(prev, curr)
}

/// Get the latest usage sample from a CpuHistory instance.
pub fn get_latest_from_history(history: &CpuHistory) -> Option<f32> {
    history.latest()
}

/// Get all samples from a CpuHistory instance.
pub fn get_samples_from_history(history: &CpuHistory) -> &[(f32, Instant)] {
    history.samples()
}

/// Get the count of samples from a CpuHistory instance.
pub fn get_count_from_history(history: &CpuHistory) -> usize {
    history.count()
}
