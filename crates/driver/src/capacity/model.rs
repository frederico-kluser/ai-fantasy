//! Byte budgets and monotonic timestamps for an isolated probe.

/// Bytes in one mebibyte.
pub const MIB: u64 = 1 << 20;
/// Bytes in one gibibyte.
pub const GIB: u64 = 1 << 30;
/// Maximum observation gap or age, in microseconds.
pub const WINDOW_US: u64 = 250_000;
/// Full-stall time which triggers cancellation in one window, in microseconds.
pub const STALL_US: u64 = 50_000;

/// Physical availability at collection time, rounded down in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Available {
    /// Linux MemAvailable.
    pub ram: u64,
    /// Free bytes on the monitored adapter.
    pub device: u64,
    /// Available bytes on the destination filesystem.
    pub disk: u64,
}

/// Bytes already charged, or additional simultaneous demand. Round demand up.
///
/// Pinned bytes must already be in RSS. Probe buffers must already be in the
/// device total. A promise remains charged until the whole attempt is released.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Footprint {
    /// Combined resident bytes including helper processes.
    pub rss: u64,
    /// Page-locked subset of RSS.
    pub pinned: u64,
    /// All device allocations, including context, modules and pending copies.
    pub device: u64,
    /// Probe payload subset before the arena allocator is available.
    pub buffers: u64,
    /// Additional disk space, including copies and journal. Zero for measurements.
    pub disk: u64,
}

/// Monotonic Linux PSI counters and cgroup out-of-memory indication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pressure {
    /// System-wide memory `full total` in microseconds.
    pub system_us: u64,
    /// Cumulative group memory `full total` in microseconds.
    pub group_us: u64,
    /// A group out-of-memory event was recorded.
    pub oom: bool,
}

/// One complete reading. A missing field invalidates the entire sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    /// Monotonic microseconds at the start of collection.
    pub at_us: u64,
    /// Free capacity before outstanding promises.
    pub free: Available,
    /// Current charges across the project.
    pub used: Footprint,
    /// Monotonic pressure observations.
    pub pressure: Pressure,
}

/// Commands are explicit. Only `Begin` starts a new attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Poll without authorizing any new allocation.
    Observe,
    /// Start with a new peak estimate.
    Begin(Footprint),
    /// Request incremental capacity for a live attempt.
    Grow(u64, Footprint),
    /// Register an already durable, strictly newer revision for this attempt.
    Confirm(u64, u64),
    /// Close admission and request an orderly stop of the specified attempt.
    Pause(u64),
}

/// The limit or precondition responsible for a closed gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// First observation has no pressure delta yet.
    Baseline,
    /// Invalid command, revision or attempt.
    Order,
    /// The previous worker has not yet been reaped.
    Release,
    /// A required input could not be read.
    Missing,
    /// Gap or observation age exceeds the deadline.
    Stale,
    /// Time reversed or an observation was replayed.
    Clock,
    /// Pressure counter regressed or the fixed history filled.
    Counter,
    /// The cgroup experienced an out-of-memory event.
    Oom,
    /// System-wide full stalls reached the threshold.
    SystemPressure,
    /// Group full stalls reached the threshold.
    GroupPressure,
    /// Available or projected physical RAM is too low.
    Ram,
    /// Group RSS exceeds the permitted peak.
    Rss,
    /// Page-locked memory exceeds the subset limit.
    Pinned,
    /// Device footprint exceeds the project maximum.
    Device,
    /// Remaining global device memory is insufficient.
    Headroom,
    /// Probe payload would exceed the pre-arena limit.
    Probe,
    /// Not enough disk for the entire publication.
    Disk,
    /// Arithmetic overflow while accounting.
    Overflow,
    /// Inconsistent totals or invalid measurements.
    Invalid,
    /// Normal pause requested by the owner.
    Requested,
}

/// Supervisor outcome for exactly one observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Safe observation without an active attempt.
    Idle,
    /// Continue existing work without additional allocation.
    Monitor,
    /// Begin a new attempt with the declared budget.
    Admit,
    /// Allocate only the additional bytes just requested.
    Reserve,
    /// A new durable recovery point has been recorded.
    Confirm,
    /// Do not perform the requested operation.
    Refuse(Cause),
    /// Close submissions and stop at an intact boundary.
    Retreat(Cause),
    /// Cancel immediately. No new work may start.
    Interrupt(Cause),
}

/// Immutable record emitted before the caller acts on the decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Monotonic microseconds at decision time.
    pub at_us: u64,
    /// Last issued attempt identifier. Zero means none issued.
    pub attempt: u64,
    /// Last durable revision, preserved on interruption.
    pub confirmed: u64,
    /// Decision and cause, if applicable.
    pub decision: Decision,
}

impl Event {
    /// True only for the successful request being processed, never for a poll.
    #[must_use]
    pub fn permits_growth(&self) -> bool {
        matches!(self.decision, Decision::Admit | Decision::Reserve)
    }
}
