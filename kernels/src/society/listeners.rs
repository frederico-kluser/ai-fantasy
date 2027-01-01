//! FUT-03. One lane builds the local index and projects one confirmed speech.
use crate::{Check, Fault, Page, draws::Key, require};

const HEADER: u32 = 12;
const GROUP: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Layout {
    cast: u32,
    people: u32,
    barriers: u32,
    count: u32,
}

impl Layout {
    fn read(p: &Page) -> Check<Self> {
        require(p.len() >= 14, Fault::Invalid)?;
        let (sites, cast, count, barriers) = (p.get(10), p.get(11), p.get(12), p.get(13));
        require(
            sites <= 256 && cast <= 8 && count <= 100 && barriers <= 128,
            Fault::Capacity,
        )?;
        let map = Self {
            cast: 14 + sites,
            people: 14 + sites + cast,
            barriers: 14 + sites + cast + 4 * count,
            count,
        };
        require(p.len() == map.barriers + 3 * barriers, Fault::Invalid)?;
        require(p.get(0) != GROUP && p.get(2) < cast, Fault::Invalid)?;
        require(cast <= count, Fault::Missing)?;
        let mask = p.get(3);
        if mask != GROUP {
            require(
                mask < 1 << cast && mask & (1 << p.get(2)) == 0,
                Fault::Invalid,
            )?;
        }
        require(p.get(4) <= 2 && p.get(5) <= 10_000, Fault::Range)?;
        require(p.get(8) <= 1 && (1..=32).contains(&p.get(9)), Fault::Range)?;
        Ok(map)
    }

    fn site(self, p: &Page, id: u32) -> Check {
        for k in 14..self.cast {
            if p.get(k) == id {
                return Ok(());
            }
        }
        Err(Fault::Missing)
    }

    fn validate(self, p: &Page) -> Check {
        for k in self.cast..self.people {
            for earlier in self.cast..k {
                require(p.get(k) != p.get(earlier), Fault::Duplicate)?;
            }
        }
        for i in 0..self.count {
            let row = self.people + 4 * i;
            self.site(p, p.get(row + 1))?;
            require(p.get(row + 3) <= 1, Fault::Invalid)?;
        }
        for i in 0..p.get(13) {
            let row = self.barriers + 3 * i;
            self.site(p, p.get(row))?;
            require(matches!(p.get(row + 2), 3 | 4 | 6), Fault::Invalid)?;
        }
        Ok(())
    }

    fn row(self, p: &Page, rank: u32) -> u32 {
        self.people + 4 * p.output(HEADER + rank)
    }

    fn cast_slot(self, p: &Page, id: u32) -> Option<u32> {
        for k in self.cast..self.people {
            if p.get(k) == id {
                return Some(k - self.cast);
            }
        }
        None
    }
}

fn cell(place: u32, number: u32) -> u64 {
    ((place as u64) << 32) | number as u64
}

fn key(p: &Page, row: u32) -> u64 {
    cell(p.get(row + 1), p.get(row + 2) / 8)
}

// Heap sort the input references in the output page. An initial ID ordering
// checks uniqueness and gives the exhaustive control its independent scan.
fn greater(p: &Page, a: u32, b: u32, spatial: bool) -> bool {
    if spatial {
        let (left, right) = (key(p, a), key(p, b));
        if left != right {
            return left > right;
        }
    }
    p.get(a) > p.get(b)
}

fn swap(p: &mut Page, a: u32, b: u32) {
    let old = p.output(HEADER + a);
    p.fill(HEADER + a, p.output(HEADER + b));
    p.fill(HEADER + b, old);
}

fn sink(p: &mut Page, map: Layout, mut root: u32, end: u32, spatial: bool) {
    while 2 * root + 1 < end {
        let mut child = 2 * root + 1;
        let right = child + 1;
        if right < end && greater(p, map.row(p, right), map.row(p, child), spatial) {
            child = right;
        }
        if !greater(p, map.row(p, child), map.row(p, root), spatial) {
            break;
        }
        swap(p, root, child);
        root = child;
    }
}

fn sort(p: &mut Page, map: Layout, spatial: bool) {
    for root in (0..map.count / 2).rev() {
        sink(p, map, root, map.count, spatial);
    }
    for end in (1..map.count).rev() {
        swap(p, 0, end);
        sink(p, map, 0, end, spatial);
    }
}

fn index(p: &mut Page, map: Layout) -> Check {
    for i in 0..map.count {
        p.put(i)?;
    }
    sort(p, map, false);
    for i in 1..map.count {
        require(
            p.get(map.row(p, i - 1)) != p.get(map.row(p, i)),
            Fault::Duplicate,
        )?;
    }
    if p.get(8) == 1 {
        return Ok(());
    }
    sort(p, map, true);
    let (mut prefix, mut groups) = (0, 0);
    while prefix < map.count {
        let bucket = key(p, map.row(p, prefix));
        let mut count = 1;
        while prefix + count < map.count && key(p, map.row(p, prefix + count)) == bucket {
            count += 1;
        }
        p.emit([(bucket >> 32) as u32, bucket as u32, prefix, count])?;
        prefix += count;
        groups += 1;
    }
    p.fill(6, groups);
    Ok(())
}

// Return an occupancy prefix, not a cell index. Missing cells consume no space.
fn lower(p: &Page, n: u32, target: u64) -> u32 {
    let (mut lo, mut hi) = (0, p.output(6));
    let mut prefix = n;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let k = HEADER + n + 4 * mid;
        if cell(p.output(k), p.output(k + 1)) < target {
            lo = mid + 1;
        } else {
            prefix = p.output(k + 2);
            hi = mid;
        }
    }
    prefix
}

fn span(p: &Page, row: u32, n: u32, radius: u32) -> (u32, u32) {
    if p.get(8) == 1 {
        return (0, n);
    }
    let (place, x) = (p.get(row + 1), p.get(row + 2));
    let left = ((x as i64 - radius as i64).max(0) / 8) as u32;
    let right = 1 + ((x as u64 + radius as u64) / 8) as u32;
    (
        lower(p, n, cell(place, left)),
        lower(p, n, cell(place, right)),
    )
}

struct Voice {
    map: Layout,
    place: u32,
    x: u32,
    open: u32,
    start: u32,
    end: u32,
}

impl Voice {
    fn locate(p: &mut Page, map: Layout) -> Check<Self> {
        let open = match p.get(4) {
            0 => 1,
            1 => 8 - p.get(5) / 2000,
            _ => 30,
        };
        let mut total = 0;
        let mut source = None;
        for i in 0..map.count {
            let row = map.row(p, i);
            let (start, end) = span(p, row, map.count, 2 * open);
            require(start <= i && i < end, Fault::Invalid)?;
            total += end - start - 1;
            if p.get(row) == p.output(2) {
                source = Some((row, start, end));
            }
        }
        let (row, start, end) = source.ok_or(Fault::Missing)?;
        p.fill(7, end - start - 1);
        p.fill(9, total);
        p.fill(10, map.count * (map.count - 1));
        Ok(Self {
            map,
            place: p.get(row + 1),
            x: p.get(row + 2),
            open,
            start,
            end,
        })
    }

    // Simulation model §8.2. Barriers are strictly between the endpoints.
    fn reach(&self, p: &Page, x: u32) -> u32 {
        let mut loss = 0;
        let volume = p.get(4);
        for i in 0..p.get(13) {
            let k = self.map.barriers + 3 * i;
            let at = p.get(k + 1);
            let kind = p.get(k + 2);
            let local = (p.get(k) == self.place) & (at > x.min(self.x)) & (at < x.max(self.x));
            let blocked = (volume != 2) & ((kind == 3) | (kind == 6));
            let muffled = ((volume == 1) & (kind == 4)) | ((volume == 2) & (kind == 6));
            let stop = self.open * u32::from(local & blocked);
            let half = self.open.div_ceil(2) * u32::from(local & muffled);
            loss = loss.max(stop).max(half);
        }
        self.open - loss
    }

    // Reserve 2 for a fragment candidate. Finalize it in a separate pass.
    fn channel(&self, p: &Page, row: u32, role: u32) -> u32 {
        let x = p.get(row + 2);
        let reach = self.reach(p, x);
        let distance = self.x.abs_diff(x);
        let audible = (p.get(row + 1) == self.place) & (reach != 0) & (distance <= 2 * reach);
        let direct = (distance <= reach) & focused(p, row, role);
        u32::from(audible) * (2 - u32::from(direct))
    }

    fn append(&self, p: &mut Page, rank: u32, role: u32) -> Check {
        let row = self.map.row(p, rank);
        let mut channel = 0;
        if role != 3 && rank >= self.start && rank < self.end {
            channel = self.channel(p, row, role);
        }
        p.emit([p.get(row), role, channel, 0, 0])
    }

    fn participant(&self, p: &Page, slot: u32) -> Check<(u32, u32)> {
        let id = p.get(self.map.cast + slot);
        for rank in 0..self.map.count {
            if p.get(self.map.row(p, rank)) == id {
                return Ok((rank, role(p, slot)));
            }
        }
        Err(Fault::Missing)
    }

    fn witness(&self, p: &Page, cursor: &mut u32) -> Check<(u32, u32)> {
        while *cursor < self.map.count {
            let rank = *cursor;
            *cursor += 1;
            let id = p.get(self.map.row(p, rank));
            if self.map.cast_slot(p, id).is_none() {
                return Ok((rank, 0));
            }
        }
        Err(Fault::Missing)
    }

    fn project(&self, p: &mut Page) -> Check {
        let (size, cast) = (p.get(9), p.get(11));
        let (mut pending, mut cursor) = (0, 0);
        for i in 0..self.map.count {
            let (rank, role) = if i < cast {
                self.participant(p, i)?
            } else {
                if pending == 0 {
                    pending = (self.map.count - i).min(size);
                    p.put(pending)?;
                    p.fill(5, p.output(5) + 1);
                }
                pending -= 1;
                self.witness(p, &mut cursor)?
            };
            self.append(p, rank, role)?;
        }
        require(pending == 0, Fault::Invalid)
    }
}

// Consume only candidate addresses. Neither paging nor search order enters
// Philox. The frame is still private until every candidate has a receipt.
fn fragment(p: &mut Page, k: u32) -> Check {
    let key = Key(p.get(6), p.get(7));
    let counter = [0x0505, p.output(k), p.get(0), p.get(1)];
    let draw = key.draw(counter, 10_000, 64).ok_or(Fault::Rejected)?;
    let chance = if p.get(4) == 0 { 5000 } else { 3000 };
    p.fill(k + 2, 2 * (draw.value < chance) as u32);
    p.fill(k + 3, draw.attempt + 1);
    p.fill(k + 4, draw.word);
    Ok(())
}

fn finalize(p: &mut Page, mut k: u32) -> Check {
    let mut remaining = p.get(11);
    let mut confirmed = 0;
    while k < p.written() {
        if remaining == 0 {
            remaining = p.output(k);
            k += 1;
        }
        if p.output(k + 2) == 2 {
            fragment(p, k)?;
        }
        confirmed += (p.output(k + 2) != 0) as u32;
        remaining -= 1;
        k += 5;
    }
    p.fill(8, confirmed);
    Ok(())
}

fn role(p: &Page, slot: u32) -> u32 {
    if slot == p.get(2) {
        return 3;
    }
    let mask = p.get(3);
    if mask != GROUP && mask & (1 << slot) != 0 {
        2
    } else {
        1
    }
}

fn focused(p: &Page, row: u32, role: u32) -> bool {
    let addressed = role == 2 || (role == 1 && p.get(3) == GROUP);
    addressed || p.get(4) == 2 || (p.get(4) != 0 && p.get(row + 3) == 1)
}

pub fn run(p: &mut Page) -> Check {
    let map = Layout::read(p)?;
    map.validate(p)?;
    let speaker = p.get(map.cast + p.get(2));
    p.emit([
        p.get(0),
        p.get(1),
        speaker,
        map.count,
        p.get(11),
        0,
        0,
        0,
        0,
        0,
        0,
        p.get(8),
    ])?;
    index(p, map)?;
    let base = p.written();
    Voice::locate(p, map)?.project(p)?;
    finalize(p, base)
}
