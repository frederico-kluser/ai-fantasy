//! FUT-05. One resident's authorized receipt index and private decisions.
use crate::{Check, Fault, Page, require};

const NONE: u32 = u32::MAX;
const DAY: u32 = 86400;
const HEADER: u32 = 12;
const EPISODE: u32 = 12;
const ROW: u32 = 14;

fn topic(id: u32) -> Check {
    require(id >= 1 && id <= 4, Fault::Unknown)
}

// Registration transports the full HCB1 fact and disclosure tables. This
// lookup admits only a receipt delivered to this resident in this revision.
fn evidence(p: &Page, start: u32) -> Check<u32> {
    let n = p.get(start);
    let count = p.get(start + 1);
    require(n <= 64 && count <= 64, Fault::Capacity)?;
    let notices = start + 2 + n * 14;
    require(p.len() == notices + count * 7, Fault::Invalid)?;
    let mut selected = NONE;
    for i in 0..count {
        let r = notices + i * 7;
        if p.get(r) == p.get(8) && p.get(r + 3) == p.get(1) && p.get(r + 1) == p.get(3) {
            require(selected == NONE, Fault::Ambiguous)?;
            selected = r;
        }
    }
    require(selected != NONE, Fault::Denied)?;
    require(p.get(selected + 2) == p.get(2), Fault::Time)?;
    Ok(selected)
}

fn fact(p: &Page, start: u32) -> Check<u32> {
    for i in 0..p.get(start) {
        let f = start + 2 + i * 14;
        if p.get(f) == p.get(8) {
            return Ok(f);
        }
    }
    Err(Fault::Missing)
}

fn disclose(value: u32, allowed: bool) -> u32 {
    if allowed { value } else { NONE }
}

fn receive(p: &mut Page) -> Check {
    require(p.len() >= 12, Fault::Invalid)?;
    let n = p.get(9);
    require(n < 64 && p.len() >= 12 + n, Fault::Capacity)?;
    topic(p.get(5))?;
    let impact = p.get(7) as i32;
    let importance = if impact < 0 {
        u32::MAX - p.get(7) + 1
    } else {
        p.get(7)
    };
    require(importance <= 10000, Fault::Range)?;
    require(p.get(4) <= p.get(2), Fault::Time)?;
    for i in 0..n {
        require(p.get(10 + i) != p.get(8), Fault::Duplicate)?;
    }
    let r = evidence(p, 10 + n)?;
    let f = fact(p, 10 + n)?;
    let fields = p.get(r + 4);
    let peak = p.get(r + 6);
    require(peak > 0 && peak <= 10000, Fault::Range)?;
    p.emit([p.get(8), n + 1, p.get(2)])?;
    p.put(disclose(p.get(f + 8), fields & 1 != 0 && peak >= 5000))?;
    p.put(p.get(5))?;
    p.put(disclose(p.get(6), peak >= 3000))?;
    p.put(disclose(p.get(f + 6), peak >= 3000))?;
    p.put(disclose(p.get(f + 11), fields & 8 != 0 && peak >= 3000))?;
    p.emit([p.get(7), peak, p.get(r + 5), importance])?;
    p.put(if impact < 0 {
        2
    } else if impact > 0 {
        9
    } else {
        10
    })
}

fn episode(i: u32) -> u32 {
    HEADER + i * EPISODE
}

fn reinforcement(p: &Page, i: u32) -> u32 {
    episode(p.get(10)) + 3 * i
}

// Same receipt curve as mind/memory. A later telling only changes recency.
fn fidelity(p: &Page, k: u32, at: u32) -> u32 {
    let age = u64::from(at - p.get(k + 2));
    let days = 1 + 3649 * u64::from(p.get(k + 11).min(10000)) / 10000;
    let half = days * u64::from(DAY);
    (u64::from(p.get(k + 9).min(10000)) * half / (half + age)) as u32
}

fn cause(p: &Page, base: u32) -> Check {
    let n = p.get(5);
    require(n <= 16 && p.len() == base + n * 6, Fault::Invalid)?;
    for i in 0..n {
        let k = base + i * 6;
        if p.get(k) == p.get(4) && p.get(k + 1) == 0 {
            require(p.get(k + 2) == p.get(1) && p.get(k + 3) == 1, Fault::Denied)?;
            return require(p.get(k + 4) == p.get(2) && p.get(k + 5) == 0, Fault::Time);
        }
    }
    Err(Fault::Missing)
}

fn recount(p: &mut Page, end: u32) -> Check {
    let id = p.get(3);
    require(id > 0 && id <= p.get(10), Fault::Missing)?;
    let k = episode(id - 1);
    let now = p.get(2);
    require(p.get(6) <= now && p.get(k + 2) < now, Fault::Time)?;
    require(fidelity(p, k, now) != 0, Fault::Missing)?;
    cause(p, end)?;
    for i in 0..p.get(11) {
        let r = reinforcement(p, i);
        require(p.get(r) != id || p.get(r + 1) != p.get(4), Fault::Duplicate)?;
    }
    require(p.get(11) < 64, Fault::Capacity)?;
    p.emit([id, p.get(4), now])
}

struct Index {
    active: u64,
    authors: u64,
    topics: u64,
}

fn index(p: &Page) -> Index {
    let mut keys = Index {
        active: 0,
        authors: 0,
        topics: 0,
    };
    for i in 0..p.get(10) {
        let k = episode(i);
        if p.get(k + 2) > p.get(3) {
            continue;
        }
        let level = fidelity(p, k, p.get(3));
        if level == 0 {
            continue;
        }
        let bit = 1_u64 << i;
        keys.active |= bit;
        if level >= 5000 && p.get(k + 3) == p.get(5) {
            keys.authors |= bit;
        }
        if p.get(k + 4) == p.get(4) {
            keys.topics |= bit;
        }
    }
    keys
}

fn relevance(p: &Page, keys: &Index, i: u32, level: u32) -> u32 {
    let bit = 1_u64 << i;
    let k = episode(i);
    let mut matches = (keys.topics & bit != 0) as u32;
    let mut cues = 1;
    if p.get(5) != NONE {
        matches += (keys.authors & bit != 0) as u32;
        cues += 1;
    }
    for j in 0..2 {
        let cue = p.get(6 + j);
        if cue != NONE {
            matches += (level >= 3000 && p.get(k + 6 - j) == cue) as u32;
            cues += 1;
        }
    }
    matches * 10000 / cues
}

fn recency(p: &Page, k: u32) -> (u32, u32) {
    let mut latest = p.get(k + 2);
    let mut count = 0;
    for i in 0..p.get(11) {
        let r = reinforcement(p, i);
        if p.get(r) == p.get(k + 1) && p.get(r + 2) <= p.get(3) {
            count += 1;
            latest = latest.max(p.get(r + 2));
        }
    }
    let elapsed = u64::from(p.get(3) - latest);
    let recent = 10000 * u64::from(DAY) / (u64::from(DAY) + elapsed);
    (recent as u32, count)
}

fn row(i: u32) -> u32 {
    1 + ROW * i
}

fn rank(p: &Page, k: u32, score: u32) -> u32 {
    let count = (p.written() - 1) / ROW;
    for i in 0..count {
        let pos = row(i);
        let other = p.output(pos + 11);
        let at = p.output(pos + 1);
        let earlier = p.get(k + 2) > at || (p.get(k + 2) == at && p.get(k + 1) < p.output(pos));
        if score > other || (score == other && earlier) {
            return i;
        }
    }
    count
}

fn reserve(p: &mut Page, pos: u32) -> Check {
    if p.written() < row(p.get(8)) {
        for _ in 0..ROW {
            p.put(0)?;
        }
    }
    let mut end = p.written();
    while end > pos + ROW {
        end -= 1;
        p.fill(end, p.output(end - ROW));
    }
    Ok(())
}

fn place(p: &mut Page, keys: &Index, i: u32) -> Check {
    let k = episode(i);
    let level = fidelity(p, k, p.get(3));
    let related = relevance(p, keys, i, level);
    let (recent, count) = recency(p, k);
    let importance = p.get(k + 11);
    let score = 2000 * recent / 10000 + 3000 * importance / 10000 + 5000 * related / 10000;
    let pos = row(rank(p, k, score));
    if pos >= row(p.get(8)) {
        return Ok(());
    }
    reserve(p, pos)?;
    p.fill(pos, p.get(k + 1));
    p.fill(pos + 1, p.get(k + 2));
    p.fill(pos + 2, disclose(p.get(k + 3), level >= 5000));
    p.fill(pos + 3, p.get(k + 4));
    for j in 4..7 {
        p.fill(pos + j, disclose(p.get(k + 1 + j), level >= 3000));
    }
    p.fill(pos + 7, p.get(k + 8));
    p.fill(pos + 8, level);
    p.fill(pos + 9, recent);
    p.fill(pos + 10, related);
    p.fill(pos + 11, score);
    p.fill(pos + 12, count);
    p.fill(pos + 13, p.get(k + 10));
    Ok(())
}

fn answer(p: &Page) -> u32 {
    let mut loss = 0;
    let mut gain = 0;
    let count = (p.written() - 1) / ROW;
    for i in 0..count {
        let pos = row(i);
        let impact = p.output(pos + 7) as i32;
        if impact < 0 {
            loss += p.output(pos + 11);
        } else if impact > 0 {
            gain += p.output(pos + 11);
        }
    }
    if loss > gain {
        12
    } else if gain > loss {
        11
    } else {
        2
    }
}

fn inspect(p: &mut Page, end: u32) -> Check {
    require(p.len() == end && p.get(9) == 1, Fault::Invalid)?;
    require(p.get(8) > 0 && p.get(8) <= 8, Fault::Range)?;
    require(p.get(3) <= p.get(2), Fault::Time)?;
    topic(p.get(4))?;
    let keys = index(p);
    p.put(0)?;
    for i in 0..p.get(10) {
        if keys.active & (1_u64 << i) != 0 {
            place(p, &keys, i)?;
        }
    }
    p.fill(0, answer(p));
    Ok(())
}

/// One HCS1 operation per row. Private state and answer space have independent caps.
pub fn run(p: &mut Page) -> Check {
    require(p.len() >= HEADER, Fault::Invalid)?;
    require(p.get(1) != NONE, Fault::Invalid)?;
    if p.get(0) == 0 {
        return receive(p);
    }
    require(p.get(10) <= 64 && p.get(11) <= 64, Fault::Capacity)?;
    let end = reinforcement(p, p.get(11));
    require(end <= p.len(), Fault::Invalid)?;
    for i in 0..p.get(10) {
        let k = episode(i);
        require(
            p.get(k + 9) <= 10000 && p.get(k + 11) <= 10000,
            Fault::Range,
        )?;
    }
    match p.get(0) {
        1 => inspect(p, end),
        2 => recount(p, end),
        _ => Err(Fault::Unknown),
    }
}
