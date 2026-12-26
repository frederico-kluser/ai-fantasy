//! Affordable goals are computed from the audited closing balance and
//! the longest uninterrupted free span on the following day.
use super::*;
#[derive(Clone, Copy, Default)]
pub(super) struct Item {
    pub at: u32,
    pub id: u32,
    pub flag: u32,
    pub kind: u32,
    pub subject: u32,
    pub amount: u32,
    pub value: u32,
    pub count: u32,
    pub term: u32,
    pub feature: u32,
}
impl Item {
    fn read(l: List, i: u32) -> Check<Self> {
        let r = |k| l.at(i, k);
        let item = Self {
            at: r(0),
            id: r(1),
            flag: r(2),
            kind: r(3),
            subject: r(4),
            amount: r(5),
            value: r(6),
            count: r(7),
            term: r(8),
            feature: r(9),
        };
        require((1..=32).contains(&item.id), Fault::Capacity)?;
        require(
            r(10) <= 1 && (r(10) == 1 || item.flag == 642 || item.flag >= 620 && item.flag < 640),
            Fault::Denied,
        )?;
        // The explicit no-home fact has no numeric housing attributes.
        // Normalize absent fields before measuring any of the deficits.
        if item.flag == 613 {
            return Ok(Self {
                amount: 0,
                value: 0,
                count: 0,
                term: 0,
                ..item
            });
        }
        Ok(item)
    }
    pub fn key(self) -> (u32, u32) {
        (self.at, self.id)
    }
    pub fn home(self) -> u32 {
        if self.flag == 613 { NONE } else { self.subject }
    }
    pub fn target(self) -> u32 {
        if self.flag == 634 {
            self.term
        } else {
            self.subject
        }
    }
    pub fn offer(self) -> bool {
        (630..=634).contains(&self.flag)
    }
    fn dwelling(self) -> bool {
        self.kind == 1
            && [self.amount, self.term, self.value, self.count]
                .iter()
                .all(|&v| v <= 10000)
    }
    fn valid(self, who: u32, coin: u32) -> Check {
        let ok = match self.flag {
            610..=612 | 620..=622 => self.dwelling(),
            613 => self.kind == 2,
            630..=634 => {
                self.count == coin
                    && self.amount != NONE
                    && self.value != NONE
                    && self.valid_target()
            }
            641 => self.kind == 1 && self.value <= 10000,
            642 => self.kind == 0 && self.subject != who && self.value <= 10000,
            643 => self.kind == 2 && self.term != NONE && self.value <= 1,
            644 => self.kind == 2 && self.term > 0 && (1..NONE).contains(&self.value),
            645 => {
                self.kind == 2
                    && self.count == coin
                    && self.amount != NONE
                    && self.term < NONE
                    && self.term > self.at
            }
            _ => false,
        };
        require(ok, Fault::Denied)
    }
    fn valid_target(self) -> bool {
        if self.flag == 634 {
            self.kind == 2 && self.term != NONE && self.feature == 0
        } else {
            self.kind == 1 && (self.feature != 0 || self.flag == 633)
        }
    }
}
#[derive(Default)]
pub(super) struct Log {
    entries: [Item; 22],
    n: usize,
    pub current: Item,
    pub peer: Item,
    pub fear: Item,
    pub credit: Item,
}
impl Log {
    pub fn items(&self) -> impl DoubleEndedIterator<Item = Item> + '_ {
        self.entries[..self.n].iter().copied()
    }
    fn add(&mut self, r: Item) -> Check {
        match r.flag {
            610..=613 => {
                self.current = r;
                self.fear = Item::default()
            }
            641 => {
                require(
                    self.current.id != 0 && self.current.home() == r.subject,
                    Fault::Denied,
                )?;
                self.fear = r
            }
            642 => self.peer = r,
            644 => require(
                self.items()
                    .any(|e| e.offer() && e.id == r.term && e.at < r.at),
                Fault::Denied,
            )?,
            645 => self.credit = r,
            _ => (),
        }
        self.entries[self.n] = r;
        self.n += 1;
        Ok(())
    }
    fn read(l: List, day: u32, who: u32, coin: u32, mut seen: u32) -> Check<Self> {
        let mut out = Self::default();
        let mut rows = mask(l.n)?;
        require(l.n <= 22, Fault::Capacity)?;
        while rows != 0 {
            let i = bits(rows)
                .min_by_key(|&i| (l.at(i, 0), l.at(i, 1)))
                .ok_or(Fault::Missing)?;
            if l.at(i, 0) > day {
                break;
            }
            let r = Item::read(l, i)?;
            r.valid(who, coin)?;
            require(seen & (1 << (r.id - 1)) == 0, Fault::Denied)?;
            seen |= 1 << (r.id - 1);
            out.add(r)?;
            rows &= !(1 << i)
        }
        require(out.current.id != 0, Fault::Denied)?;
        for r in out.items().filter(|v| (620..=622).contains(&v.flag)) {
            require(
                out.items()
                    .filter(|x| x.offer() && x.feature == r.id)
                    .count()
                    == 1,
                Fault::Denied,
            )?
        }
        Ok(out)
    }
}
fn free(occupied: List, at: u32, until: u32) -> Check<u32> {
    let mut best = 0;
    let mut cursor = at;
    let mut pending = mask(occupied.n)?;
    while pending != 0 {
        let i = bits(pending)
            .min_by_key(|&i| occupied.at(i, 0))
            .ok_or(Fault::Missing)?;
        let (a, b) = (occupied.at(i, 0), occupied.at(i, 1));
        require(b >= a, Fault::Invalid)?;
        pending &= !(1 << i);
        if a >= until {
            break;
        }
        if a != b {
            best = best.max(a.saturating_sub(cursor));
            cursor = cursor.max(b)
        }
    }
    Ok(best.max(until.saturating_sub(cursor)))
}
pub(super) struct Funds {
    pub cash: u32,
    pub credit: u32,
    pub gap: u32,
    pub until: u32,
}
fn labels(values: List) -> Check<u32> {
    let mut seen = 0;
    for i in 0..values.n {
        let r = |k| values.at(i, k);
        require(r(0) <= 3 && (2..=4).all(|k| r(k) <= 10000), Fault::Range)?;
        require(
            seen & r(5) == 0 && (r(6) | r(7)) & !r(5) == 0,
            Fault::Duplicate,
        )?;
        require(
            !(0..i).any(|j| (values.at(j, 0), values.at(j, 1)) == (r(0), r(1))),
            Fault::Duplicate,
        )?;
        seen |= r(5)
    }
    Ok(seen)
}
pub(super) fn run(c: &mut Call) -> Check {
    let at = c.range(86400, NONE - 86400)?;
    let (who, coin, cash, reserved, closing) =
        (c.next()?, c.next()?, c.next()?, c.next()?, c.next()?);
    require(
        cash == closing && reserved <= cash && at % 86400 == 0,
        Fault::Conflict,
    )?;
    let until = at + 86400;
    let gap = free(c.table(2)?, at, until)?;
    let values = c.table(8)?;
    let log = Log::read(c.table(11)?, at, who, coin, labels(values)?)?;
    let credit = if log.credit.term > at {
        log.credit.amount
    } else {
        0
    };
    let funds = Funds {
        cash: cash - reserved,
        credit,
        gap,
        until,
    };
    let scene = choice::Outlook::new(&log, values, funds);
    scene.report(c, reserved)
}
