//! Strict parsing of Linux and NVIDIA text interfaces.

use crate::capacity::MIB;

fn unique<I: Iterator>(mut iter: I) -> Option<I::Item> {
    let first = iter.next()?;
    iter.next().is_none().then_some(first)
}

fn fields<'a>(text: &'a str, key: &str) -> Option<std::str::SplitWhitespace<'a>> {
    unique(text.lines().filter_map(|line| {
        let mut words = line.split_whitespace();
        (words.next()? == key).then_some(words)
    }))
}

pub fn kib(text: &str, key: &str) -> Option<u64> {
    let mut row = fields(text, key)?;
    let value = row.next()?.parse::<u64>().ok()?;
    if row.next()? != "kB" || row.next().is_some() {
        return None;
    }
    value.checked_mul(1024)
}

pub fn stall(text: &str) -> Option<u64> {
    let total = unique(fields(text, "full")?.filter_map(|s| s.strip_prefix("total=")))?;
    total.parse().ok()
}

pub fn oom(text: &str) -> Option<bool> {
    let count = |key| unique(fields(text, key)?)?.parse::<u64>().ok();
    let attempts = count("oom")?;
    let kills = count("oom_kill")?;
    Some(attempts != 0 || kills != 0)
}

pub fn group(text: &str) -> Option<String> {
    let path = unique(text.lines())?.strip_prefix("0::/")?;
    if path.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return None;
    }
    Some(format!("/sys/fs/cgroup/{path}"))
}

pub fn device(text: &str) -> Option<(u64, u64)> {
    let (index, values) = unique(text.lines())?.split_once(',')?;
    if index.trim() != "0" {
        return None;
    }
    capacity(values)
}

pub fn selected(text: &str, id: crate::device::LocalId) -> Option<(u64, u64)> {
    let mut found = None;
    for row in text.lines() {
        let (token, values) = row.split_once(',')?;
        let actual = crate::device::LocalId::parse(token.trim()).ok()?;
        if actual == id && found.replace(capacity(values)?).is_some() {
            return None;
        }
    }
    found
}

fn capacity(values: &str) -> Option<(u64, u64)> {
    let mut fields = values.split(',').map(str::trim);
    let total = fields.next()?.parse::<u64>().ok()?;
    let free = fields.next()?.parse::<u64>().ok()?;
    if total == 0 || free > total || fields.next().is_some() {
        return None;
    }
    // The CLI reports whole MiB. Keep one unit of uncertainty on either side.
    let available = free.saturating_sub(1).checked_mul(MIB)?;
    let upper = total.checked_add(1)?.checked_mul(MIB)?;
    Some((available, upper.checked_sub(available)?))
}

pub fn disk(text: &str) -> Option<u64> {
    let mut words = text.split_whitespace();
    if words.next()? != "Avail" {
        return None;
    }
    unique(words)?.parse().ok()
}
