//! TEM-04. All mandatory phases and the candidate draft for an instant
//! belong to one lane. Independent instants and worlds may share a grid.
mod book;
mod fingerprint;
mod ledger;
mod order;
mod posting;
use crate::{
    draws::Key,
    rules::{Call, Check, Fault, List, NONE, Rule, require},
};
use book::Book;

const MAX: usize = 22;
const PENDING: u32 = NONE;
const DUP: u32 = NONE - 1;
const LATE: u32 = NONE - 2;

#[derive(Clone, Copy, Default)]
struct Decision {
    id: u32,
    hash: u64,
    status: u32,
    blocker: u32,
    first: u32,
    len: u32,
}
impl Decision {
    fn fresh(op: List, i: u32, lines: List) -> Self {
        Self {
            id: op.at(i, 1),
            hash: fingerprint::of(op, i, lines),
            status: PENDING,
            blocker: NONE,
            first: NONE,
            len: 0,
        }
    }
    fn record(&mut self, status: u32, first: u32, len: u32) {
        self.status = status;
        self.first = first;
        self.len = len;
    }
    fn emit(self, c: &mut Call) -> Check {
        c.emit([
            self.id,
            self.status,
            self.blocker,
            self.first,
            self.len,
            self.hash as u32,
            (self.hash >> 32) as u32,
        ])
    }
    fn key(self) -> (u32, u64) {
        (self.id, self.hash)
    }
}

struct Step {
    now: u32,
    key: Key,
    book: Book,
    caps: List,
    ops: List,
    lines: List,
    result: [Decision; MAX],
    ordered: [usize; MAX],
    draws: [[u32; 5]; MAX],
    draw_count: usize,
}
impl Step {
    #[inline(never)]
    fn execute(c: &mut Call) -> Check {
        let closed = c.next()?;
        let now = c.next()?;
        require(closed <= now, Fault::Time)?;
        let key = Key(c.next()?, c.next()?);
        let (book, caps) = Book::read(c, now)?;
        let prior = c.table(6)?;
        let ops = c.table(7)?;
        let lines = c.table(7)?;
        require(ops.n <= MAX as u32, Fault::Capacity)?;
        let mut s = Self {
            now,
            key,
            book,
            caps,
            ops,
            lines,
            result: [Decision::default(); MAX],
            ordered: [0; MAX],
            draws: [[0; 5]; MAX],
            draw_count: 0,
        };
        s.validate()?;
        s.classify(prior);
        s.bounds()?;
        s.settle(0)?;
        s.settle(1)?;
        s.overdue()?;
        s.arbitrate()?;
        s.emit(c)
    }
    fn count(&self) -> usize {
        self.ops.n as usize
    }
    fn op(&self, i: usize, field: u32) -> u32 {
        self.ops.at(i as u32, field)
    }
    fn validate(&self) -> Check {
        let lines = self.lines;
        let mut linked = 0u32;
        for j in 0..lines.n {
            let l = |k| lines.at(j, k);
            require(
                l(0) < self.ops.n && self.ops.at(l(0), 0) == 2,
                Fault::Missing,
            )?;
            require(l(1) <= 1 && l(4) > 0, Fault::Invalid)?;
            if l(1) == 0 {
                require(
                    l(2) < self.book.accounts && l(3) < self.book.accounts,
                    Fault::Missing,
                )?
            }
            linked |= 1 << l(0)
        }
        for i in 0..self.count() {
            let f = |k| self.op(i, k);
            let valid = match f(0) {
                0 => f(2) < self.book.accounts && f(3) != 0,
                1 => f(2).max(f(3)) < self.book.accounts && f(2) != f(3) && f(4) > 0,
                2 => linked & (1 << i) != 0,
                _ => false,
            };
            require(valid, Fault::Invalid)?
        }
        Ok(())
    }
    fn bounds(&self) -> Check {
        let (mut effects, mut slots) = (0, 0);
        for i in 0..self.count() {
            if self.result[i].status == PENDING {
                effects += match self.op(i, 0) {
                    0 => 1,
                    1 => 3,
                    _ => 0,
                }
            }
        }
        for j in 0..self.lines.n {
            let i = self.lines.at(j, 0) as usize;
            if self.result[i].status == PENDING {
                let slot = self.lines.at(j, 1);
                effects += 2 - slot;
                slots += slot;
            }
        }
        self.book.preflight(effects, slots)
    }

    fn classify(&mut self, prior: List) {
        for i in 0..self.count() {
            self.result[i] = Decision::fresh(self.ops, i as u32, self.lines);
            let mut j = i;
            while j > 0 && self.result[self.ordered[j - 1]].key() > self.result[i].key() {
                self.ordered[j] = self.ordered[j - 1];
                j -= 1;
            }
            self.ordered[j] = i;
        }
        for i in 0..self.count() {
            let d = self.result[i];
            if (0..i).any(|j| self.result[j].key() == d.key()) {
                self.result[i].status = DUP;
                continue;
            }
            if let Some(j) = (0..prior.n).find(|&j| {
                prior.at(j, 0) == d.id
                    && (prior.at(j, 1) as u64 | ((prior.at(j, 2) as u64) << 32)) == d.hash
            }) {
                self.result[i].record(10, prior.at(j, 4), prior.at(j, 5));
                self.result[i].blocker = prior.at(j, 3);
            } else if (0..prior.n).any(|j| prior.at(j, 0) == d.id)
                || self.result[..self.count()]
                    .iter()
                    .any(|e| e.id == d.id && e.hash != d.hash)
            {
                self.result[i].status = 9;
            }
        }
    }
    fn cause(&self, i: usize, bound: u32) -> Check {
        let by = self.op(i, 6);
        require(by == NONE || by < bound, Fault::Missing)
    }
    fn settle(&mut self, kind: u32) -> Check {
        let bound = self.book.effect;
        for j in 0..self.count() {
            let i = self.ordered[j];
            if self.result[i].status != PENDING || self.op(i, 0) != kind {
                continue;
            }
            self.cause(i, bound)?;
            let first = self.book.effect;
            let (a, b) = (self.op(i, 2), self.op(i, 3));
            if kind == 0 {
                let value = self.book.cash[a as usize] as i64 + b as i32 as i64;
                require(value >= 0, Fault::Funds)?;
                self.book.cash[a as usize] = u32::try_from(value).map_err(|_| Fault::Range)?;
                self.book.count(1)?;
            } else {
                match self.book.transfer(a, b, self.op(i, 4)) {
                    Err(Fault::Funds) => {
                        self.result[i].status = LATE;
                        continue;
                    }
                    Err(e) => return Err(e),
                    Ok(()) => {}
                }
            }
            self.result[i].record(0, first, self.book.effect - first)
        }
        Ok(())
    }
    fn overdue(&mut self) -> Check {
        for j in 0..self.count() {
            let i = self.ordered[j];
            if self.result[i].status == LATE {
                self.result[i].record(8, self.book.effect, 1);
                self.book.count(1)?
            }
        }
        Ok(())
    }
    fn emit(&self, c: &mut Call) -> Check {
        self.book.emit(c)?;
        let receipts = &self.result[..self.count()];
        c.put(receipts.iter().filter(|d| d.status != DUP).count() as u32)?;
        for replay in [false, true] {
            for j in 0..self.count() {
                let d = self.result[self.ordered[j]];
                if d.status != DUP && (d.status == 10) == replay {
                    require(d.status <= 11, Fault::Invalid)?;
                    d.emit(c)?
                }
            }
        }
        c.put(self.draw_count as u32)?;
        for &draw in &self.draws[..self.draw_count] {
            c.emit(draw)?
        }
        Ok(())
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    if code == Rule::Ledger {
        return ledger::run(c);
    }
    require(code == Rule::Settle, Fault::Unknown)?;
    Step::execute(c)
}
