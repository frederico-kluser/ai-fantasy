//! Account the supervisor and the single worker without acting on other PIDs.

use super::{Sensor, Worker, parse};

pub(super) struct Group {
    pub rss: u64,
    pub pinned: u64,
    pub pressure: u64,
    pub oom: bool,
}

type Read<'a> = &'a dyn Fn(&str) -> Option<String>;

fn membership(read: Read<'_>, pid: &str) -> Option<String> {
    parse::group(&read(&format!("/proc/{pid}/cgroup"))?)
}

fn metrics(read: Read<'_>, pid: &str, group: &str) -> Option<Group> {
    let status = read(&format!("/proc/{pid}/status"))?;
    let current = read(&format!("{group}/memory.current"))?
        .trim()
        .parse::<u64>()
        .ok()?;
    let pinned = parse::kib(&status, "VmPin:")?.checked_add(parse::kib(&status, "VmLck:")?)?;
    let rss = current.max(parse::kib(&status, "VmRSS:")?);
    let pressure = parse::stall(&read(&format!("{group}/memory.pressure"))?)?;
    let oom = parse::oom(&read(&format!("{group}/memory.events"))?)?;
    Some(Group {
        rss,
        pinned,
        pressure,
        oom,
    })
}

fn child(read: Read<'_>, worker: Worker, parent: &str) -> Option<Group> {
    let pid = worker.pid.to_string();
    let group = membership(read, &pid)?;
    let leaf = group.rsplit('/').next()?;
    if leaf != worker.name() || parent == group {
        return None;
    }
    let members = read(&format!("{group}/cgroup.procs"))?;
    if members.trim() != pid {
        return None;
    }
    let max = read(&format!("{group}/memory.max"))?
        .trim()
        .parse::<u64>()
        .ok()?;
    let swap = read(&format!("{group}/memory.swap.max"))?;
    if max > worker.limit || swap.trim() != "0" {
        return None;
    }
    metrics(read, &pid, &group)
}

impl Group {
    fn combined(self, other: Self) -> Option<Self> {
        Some(Self {
            rss: self.rss.checked_add(other.rss)?,
            pinned: self.pinned.checked_add(other.pinned)?,
            pressure: self.pressure.checked_add(other.pressure)?,
            oom: self.oom || other.oom,
        })
    }
}

pub(super) fn read_usage(read: Read<'_>, worker: Option<Worker>) -> Result<Group, Sensor> {
    let parent = membership(read, "self").ok_or(Sensor::Scope)?;
    let own = metrics(read, "self", &parent).ok_or(Sensor::Scope)?;
    let Some(worker) = worker else { return Ok(own) };
    let extra = child(read, worker, &parent).ok_or(Sensor::Scope)?;
    own.combined(extra).ok_or(Sensor::Scope)
}

pub(super) fn isolated(read: Read<'_>, pid: u32, attempt: u64) -> Option<()> {
    let status = read("/proc/self/status")?;
    let parent = status.lines().find_map(|l| l.strip_prefix("PPid:"))?;
    let owner = parent.trim().parse().ok()?;
    let worker = Worker {
        pid,
        owner,
        limit: Worker::CONTEXT_LIMIT,
        attempt,
    };
    let origin = membership(read, &owner.to_string())?;
    child(read, worker, &origin)?;
    Some(())
}
