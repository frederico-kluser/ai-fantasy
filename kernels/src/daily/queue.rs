//! Contiguous grants carry only unused service and eligible waiting
//! claims. Resolve every priority tie with the TEM-04 component address.
use super::{Call, Check, Fault, Key, List, NONE, require};
const MAX: usize = 40;
#[derive(Default, Clone, Copy)]
struct Bid {
    holder: u32,
    id: u32,
    used: bool,
    reason: u32,
    priority: [u32; 3],
    wait: u32,
}
impl Bid {
    fn refused(bits: u32, unused: bool, past: bool) -> u32 {
        if bits & 1 == 0 {
            1
        } else if bits & 2 == 0 {
            2
        } else if bits & 4 == 0 {
            3
        } else if unused {
            4
        } else if past {
            5
        } else {
            0
        }
    }
}
struct Slot {
    start: u32,
    end: u32,
    rows: [Bid; MAX],
    len: usize,
    order: [usize; MAX],
    eligible: usize,
}
impl Slot {
    fn new(start: u32, end: u32) -> Self {
        Self {
            start,
            end,
            rows: [Bid::default(); MAX],
            len: 0,
            order: [0; MAX],
            eligible: 0,
        }
    }
    fn wait_for(&self, id: u32) -> (u32, bool) {
        let Some(b) = self.rows[..self.len].iter().find(|b| b.holder == id) else {
            return (0, false);
        };
        (b.wait, b.reason == 0 && !b.used)
    }
    fn insert(&mut self, b: Bid) -> Check {
        let mut j = self.len;
        while j > 0 && self.rows[j - 1].holder > b.holder {
            self.rows[j] = self.rows[j - 1];
            j -= 1
        }
        require(
            j == 0 || self.rows[j - 1].holder != b.holder,
            Fault::Invalid,
        )?;
        self.rows[j] = b;
        self.len += 1;
        Ok(())
    }
    fn read(&mut self, t: List, i: u32, prev: &Self) -> Check {
        for j in 0..t.n {
            let f = |k| t.at(j, k);
            if f(0) != i {
                continue;
            }
            let (holder, id, bits) = (f(1), f(2), f(5));
            require(bits < 16 && holder != NONE, Fault::Invalid)?;
            require((0..j).all(|k| t.at(k, 2) != id), Fault::Invalid)?;
            let (waiting, unused) = if self.start == prev.end {
                prev.wait_for(holder)
            } else {
                (0, false)
            };
            let reason = Bid::refused(bits, unused, f(4) < self.start);
            let priority = [NONE - f(3), f(4), NONE - waiting];
            self.insert(Bid {
                holder,
                id,
                priority,
                reason,
                used: bits & 8 != 0,
                wait: 0,
            })?
        }
        Ok(())
    }
    fn sort(&mut self) -> u32 {
        let key = |j: usize| (self.rows[j].priority, self.rows[j].id);
        let mut anchor = NONE;
        for i in 0..self.len {
            if self.rows[i].reason != 0 {
                continue;
            }
            anchor = anchor.min(self.rows[i].id);
            let mut j = self.eligible;
            while j > 0 && key(i) < key(self.order[j - 1]) {
                self.order[j] = self.order[j - 1];
                j -= 1
            }
            self.order[j] = i;
            self.eligible += 1
        }
        anchor
    }
    fn ties(&mut self, key: Key, anchor: u32, draws: &mut [[u32; 5]; MAX]) -> Check<usize> {
        let mut pos = 0;
        let mut first = 0;
        while first < self.eligible {
            let pr = self.rows[self.order[first]].priority;
            let mut end = first + 1;
            while end < self.eligible && self.rows[self.order[end]].priority == pr {
                end += 1
            }
            for j in first..end - 1 {
                let address = [0x40000004 | ((pos as u32) << 8), 1, anchor, self.start];
                let d = key
                    .draw(address, (end - j) as u32, 64)
                    .ok_or(Fault::Rejected)?;
                self.order.swap(j, j + d.value as usize);
                draws[pos] = [anchor, pos as u32, d.value, d.word, d.attempt];
                pos += 1
            }
            first = end
        }
        Ok(pos)
    }
    fn close(&mut self, c: &mut Call, key: Key) -> Check {
        let mut draws = [[0; 5]; MAX];
        let anchor = self.sort();
        let n = self.ties(key, anchor, &mut draws)?;
        let winner = if self.eligible > 0 {
            self.order[0]
        } else {
            MAX
        };
        if winner == MAX {
            c.emit([NONE, 0, self.len as u32])?
        } else {
            let b = self.rows[winner];
            c.emit([b.holder, u32::from(b.used), self.len as u32 - 1])?
        }
        for i in 0..self.len {
            if i == winner {
                continue;
            }
            let b = &mut self.rows[i];
            if b.reason == 0 {
                b.reason = 6;
                b.wait = (NONE - b.priority[2])
                    .checked_add(self.end - self.start)
                    .ok_or(Fault::Range)?
            }
            c.emit([b.holder, b.reason])?
        }
        c.put(n as u32)?;
        for &d in &draws[..n] {
            c.emit(d)?
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let key = Key(c.next()?, c.next()?);
    let _resource = c.next()?;
    let slots = c.table(2)?;
    let bids = c.table(6)?;
    require(slots.n > 0 && bids.n <= MAX as u32, Fault::Invalid)?;
    require((0..bids.n).all(|i| bids.at(i, 0) < slots.n), Fault::Missing)?;
    let mut prev = Slot::new(0, 0);
    for i in 0..slots.n {
        let mut slot = Slot::new(slots.at(i, 0), slots.at(i, 1));
        require(
            prev.end <= slot.start && slot.start < slot.end,
            Fault::Invalid,
        )?;
        slot.read(bids, i, &prev)?;
        slot.close(c, key)?;
        prev = slot;
    }
    Ok(())
}
