//! LAR-04. Local IDs in a closed slice of a book. One row owns the two
//! sides of a move. A refused move may still issue an immutable receipt.
use super::{Call, Check, Fault, List, NONE, fingerprint, require};
pub(super) const EXACT: u64 = (1u64 << 53) - 1;
pub(super) fn wide(lo: u32, hi: u32) -> u64 {
    u64::from(lo) | (u64::from(hi) << 32)
}
fn pair(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}
const CELLS: usize = 64;
const LIMIT: usize = 24;
const GOODS: usize = 16;

#[derive(Default, Clone, Copy)]
pub(super) struct Receipt {
    key: (u32, u64),
    pub conflict: u32,
    pub entry: u32,
    pub obligation: u32,
    pub reservation: u32,
    replay: bool,
}
impl Receipt {
    fn new(rows: List, i: u32) -> Self {
        Self {
            key: (rows.at(i, 0), fingerprint::posting(rows, i)),
            conflict: 0,
            entry: NONE,
            obligation: NONE,
            reservation: NONE,
            replay: false,
        }
    }
    fn check_prior(&mut self, prior: List) {
        for i in 0..prior.n {
            let f = |k| prior.at(i, k);
            if self.key.0 != f(0) {
                continue;
            }
            if self.key.1 != u64::from(f(1)) | (u64::from(f(2)) << 32) {
                self.conflict = 1;
                continue;
            }
            self.conflict = f(3);
            self.entry = f(4);
            self.obligation = f(5);
            self.reservation = f(6);
            self.replay = true;
            break;
        }
    }
    fn write(self, c: &mut Call) -> Check {
        c.emit([
            self.replay as u32,
            self.key.0,
            self.key.1 as u32,
            (self.key.1 >> 32) as u32,
            self.conflict,
            self.entry,
            self.obligation,
            self.reservation,
        ])
    }
}
pub(super) struct Journal {
    pub now: u32,
    pub months: List,
    pub origin: i64,
    pub accounts: u32,
    pub resources: List,
    pub cash: [u64; CELLS],
    pub reserved: [u64; CELLS],
    pub total: [i64; GOODS],
    pub holds: [[u32; 7]; LIMIT],
    pub loans: [[u32; 11]; LIMIT],
    pub held: usize,
    pub debts: usize,
    pub entry: u32,
    pub next: u32,
}
impl Journal {
    fn process(c: &mut Call) -> Check {
        let now = c.next()?;
        let origin = c.next()? as i32 as i64;
        let months = c.table(1)?;
        require(
            months.n > 0 && (0..months.n).all(|i| (1..=65535).contains(&months.at(i, 0))),
            Fault::Invalid,
        )?;
        let accounts = c.range(1, CELLS as u32)?;
        let resources = Self::resource_table(c, accounts)?;
        require(c.next()? <= now, Fault::Time)?;
        let mut j = Self {
            now,
            origin,
            months,
            accounts,
            resources,
            entry: c.next()?,
            next: c.next()?,
            cash: [0; CELLS],
            reserved: [0; CELLS],
            total: [0; GOODS],
            holds: [[0; 7]; LIMIT],
            loans: [[0; 11]; LIMIT],
            held: 0,
            debts: 0,
        };
        for i in 0..resources.n * accounts {
            let n = wide(c.next()?, c.next()?);
            require(n <= EXACT, Fault::Range)?;
            j.cash[i as usize] = n;
            j.total[(i % resources.n) as usize] += n as i64
        }
        j.read_holds(c.table(7)?)?;
        j.read_loans(c.table(11)?)?;
        settle(c, &mut j)
    }
    fn resource_table(c: &mut Call, accounts: u32) -> Check<List> {
        let resources = c.table(1)?;
        require(
            (1..=GOODS as u32).contains(&resources.n) && resources.n * accounts <= CELLS as u32,
            Fault::Capacity,
        )?;
        require(
            (0..resources.n).all(|i| resources.at(i, 0) <= 1),
            Fault::Invalid,
        )?;
        Ok(resources)
    }
    fn read_holds(&mut self, h: List) -> Check {
        require(h.n <= LIMIT as u32, Fault::Capacity)?;
        for i in 0..h.n {
            let row = core::array::from_fn(|k| h.at(i, k as u32));
            let [id, a, r, lo, hi, _, protected] = row;
            let n = wide(lo, hi);
            require(n <= EXACT, Fault::Range)?;
            require(
                a < self.accounts && r < self.resources.n && n > 0 && protected < 2,
                Fault::Invalid,
            )?;
            require(
                id < self.next && (i == 0 || h.at(i - 1, 0) < id),
                Fault::Duplicate,
            )?;
            let index = self.index(a, r);
            require(n <= self.cash[index] - self.reserved[index], Fault::Funds)?;
            self.reserved[index] += n;
            self.holds[i as usize] = row;
        }
        self.held = h.n as usize;
        Ok(())
    }
    fn read_loans(&mut self, t: List) -> Check {
        require(t.n <= LIMIT as u32, Fault::Capacity)?;
        for i in 0..t.n {
            let row = core::array::from_fn(|k| t.at(i, k as u32));
            let [a, b, r, lo, hi, ol, oh, at, fact, due, p] = row;
            let (n, left) = (wide(lo, hi), wide(ol, oh));
            require(n.max(left) <= EXACT, Fault::Range)?;
            require(
                a.max(b) < self.accounts && a != b && r < self.resources.n,
                Fault::Invalid,
            )?;
            require(
                self.resources.at(r, 0) == 0 && n > 0 && p <= 1,
                Fault::Invalid,
            )?;
            require(left <= n || p == 1, Fault::Invalid)?;
            require(at <= self.now && at <= due, Fault::Time)?;
            require((0..i).all(|k| t.at(k, 8) != fact), Fault::Duplicate)?;
            self.loans[i as usize] = row;
        }
        self.debts = t.n as usize;
        Ok(())
    }
    pub fn index(&self, a: u32, r: u32) -> usize {
        (a * self.resources.n + r) as usize
    }
    fn report(&self, c: &mut Call, r: u32) -> Check {
        let mut sum = 0i64;
        let mut held = 0u64;
        let mut owed = 0u64;
        for a in 0..self.accounts {
            let i = self.index(a, r);
            require(self.cash[i] >= self.reserved[i], Fault::Funds)?;
            sum += self.cash[i] as i64;
            held += self.reserved[i]
        }
        for row in &self.loans[..self.debts] {
            if row[2] == r {
                owed += wide(row[5], row[6])
            }
        }
        require(sum == self.total[r as usize], Fault::Conflict)?;
        for v in [sum as u64, held, owed] {
            c.emit(pair(v))?
        }
        Ok(())
    }
    fn write(&self, c: &mut Call) -> Check {
        c.emit([self.now, self.entry, self.next])?;
        for i in 0..self.accounts * self.resources.n {
            c.emit(pair(self.cash[i as usize]))?
        }
        let held = &self.holds[..self.held];
        c.put(held.iter().filter(|r| r[3] | r[4] > 0).count() as u32)?;
        for &row in held {
            if row[3] | row[4] > 0 {
                c.emit(row)?
            }
        }
        c.put(self.debts as u32)?;
        for &row in &self.loans[..self.debts] {
            c.emit(row)?
        }
        Ok(())
    }
}

struct Batch {
    rows: List,
    order: [u32; LIMIT],
    receipts: [Receipt; LIMIT],
    n: usize,
}
impl Batch {
    fn process(c: &mut Call, book: &mut Journal) -> Check {
        let prior = c.table(7)?;
        let rows = c.table(11)?;
        require(rows.n <= LIMIT as u32, Fault::Capacity)?;
        let mut s = Self {
            rows,
            order: [0; LIMIT],
            receipts: [Receipt::default(); LIMIT],
            n: 0,
        };
        for i in 0..rows.n {
            require(
                rows.at(i, 1) <= 6 && (1..=EXACT).contains(&wide(rows.at(i, 5), rows.at(i, 6))),
                Fault::Invalid,
            )?;
            let mut r = Receipt::new(rows, i);
            if s.receipts[..s.n].iter().any(|x| x.key == r.key) {
                continue;
            }
            r.check_prior(prior);
            let mut j = s.n;
            while j > 0 && r.key < s.receipts[j - 1].key {
                s.order[j] = s.order[j - 1];
                s.receipts[j] = s.receipts[j - 1];
                j -= 1
            }
            s.order[j] = i;
            s.receipts[j] = r;
            s.n += 1
        }
        post(c, book, &mut s)
    }
    fn check(&mut self, book: &Journal) -> Check {
        let mut n = 0;
        let mut held = 0;
        for i in 0..self.n {
            let r = self.receipts[i];
            if r.replay || r.conflict != 0 {
                continue;
            }
            if (0..self.n).any(|j| j != i && self.receipts[j].key.0 == r.key.0) {
                self.receipts[i].conflict = 1;
                continue;
            }
            match self.rows.at(self.order[i], 1) {
                3 => held += 1,
                4 => (),
                _ => n += 1,
            }
        }
        require(
            book.entry <= NONE - n && book.next <= NONE - held,
            Fault::Range,
        )
    }
    fn write(&self, c: &mut Call) -> Check {
        c.put(self.n as u32)?;
        for replay in [false, true] {
            for &r in &self.receipts[..self.n] {
                if r.replay == replay {
                    r.write(c)?
                }
            }
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    Journal::process(c)
}
#[inline(never)]
fn settle(c: &mut Call, book: &mut Journal) -> Check {
    Batch::process(c, book)
}
fn post(c: &mut Call, book: &mut Journal, requests: &mut Batch) -> Check {
    requests.check(book)?;
    for i in 0..requests.n {
        let r = &mut requests.receipts[i];
        if !r.replay && r.conflict == 0 {
            book.apply(requests.rows, requests.order[i], r)?
        }
    }
    book.write(c)?;
    requests.write(c)?;
    for r in 0..book.resources.n {
        book.report(c, r)?
    }
    Ok(())
}
