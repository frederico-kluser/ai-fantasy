//! One causally ordered ledger per village. Credit conserves total cash.
//! An accepted meal records payment, food delivery and consumption in order.
use super::{LOAN, LOST_DAY, NONE, World, home, journal, person};

fn transfer(w: World, from: u32, to: u32, amount: u32) -> bool {
    let src = home(from) + 1;
    let dst = home(to) + 1;
    let cash = w.r.get(src);
    if cash < amount {
        return false;
    }
    w.r.put(src, cash - amount);
    w.r.put(dst, w.r.get(dst) + amount);
    true
}

fn lend(w: World) -> u32 {
    let mut opened = 0;
    for i in 0..w.loans() {
        if transfer(w, i + 5, i, LOAN) {
            w.r.put(home(i) + 4, LOAN);
            opened += 1;
        }
    }
    opened
}

/// Ask each debtor once. Whoever cannot pay the whole debt keeps it, because
/// repeating a settled operation id has no effect in the former engine.
fn collect(w: World) -> u32 {
    let mut paid = 0;
    for i in 0..w.loans() {
        let debt = home(i) + 4;
        if w.r.get(debt) > 0 && transfer(w, i, i + 5, LOAN) {
            w.r.put(debt, 0);
            paid += 1;
        }
    }
    paid
}

fn queue(w: World, day: u32) -> u32 {
    if w.density == 0 {
        return 0;
    }
    if w.fair(day) {
        6
    } else {
        u32::from(day % 3 == 2)
    }
}

fn offer(w: World, day: u32, j: u32, slot: u32) -> Option<u32> {
    let buyer = (day / 3 + j) % w.homes;
    let person = if w.lost(day) == 0 {
        w.r.get(8700 + buyer)
    } else {
        w.r.get(home(buyer) + 6)
    };
    if person == NONE {
        return None;
    }
    let vendor = (buyer + 1) % w.homes;
    let price = 1 + u32::from(w.fair(day));
    let food = home(vendor) + 2;
    let qty = w.r.get(food);
    let paid = qty > 0 && transfer(w, buyer, vendor, price);
    if paid {
        w.r.put(food, qty - 1)
    }
    let cost = price * u32::from(paid);
    let p = journal(day) + 96 + slot * 3;
    w.r.put(p, 200_000 + day * 100 + j * 10);
    w.r.put(p + 1, buyer | (vendor << 9) | (person << 18) | (cost << 27));
    // One unit, importance 10, half-saturation 1, no alternative meal.
    w.r.put(p + 2, 5 * u32::from(paid));
    Some(u32::from(paid))
}

#[derive(Default)]
struct Totals {
    turns: u32,
    work: u32,
    pairs: u32,
    meetings: u32,
    meals: u32,
    events: u32,
    rejected: u32,
    rows: u32,
    peak: u32,
    statements: u32,
    maximum: u32,
    inspected: u32,
}

impl Totals {
    fn initial(w: World) -> Self {
        if !w.r.resuming() {
            return Self::default();
        }
        let old = |i| w.r.prior(i);
        Self {
            turns: old(56),
            work: old(57),
            pairs: old(58),
            meetings: old(59),
            meals: old(60),
            events: old(61),
            rejected: old(62),
            rows: old(63),
            peak: old(64),
            statements: old(65),
            maximum: old(66),
            inspected: old(67),
        }
    }
    fn settle(&mut self, w: World, day: u32, overdue: u32, paid: u32) {
        let p = journal(day);
        let (mut proposals, mut accepted) = (0, 0);
        for j in 0..queue(w, day) {
            if let Some(units) = offer(w, day, j, proposals) {
                proposals += 1;
                accepted += units;
            }
        }
        let rows = 3 * accepted + paid;
        let read = |slot| w.r.get(p + slot);
        let events = 7 + read(1) + read(2) + read(6) + proposals + read(12) + read(13) + overdue;
        w.r.put(p + 7, proposals);
        w.r.put(p + 8, accepted);
        w.r.put(p + 9, rows);
        w.r.put(p + 10, overdue);
        w.r.put(p + 11, overdue);
        w.r.put(p + 14, events);
        self.turns += read(1);
        self.work += read(15);
        self.pairs += read(3);
        self.meetings += read(6);
        self.meals += accepted;
        self.events += events;
        self.rejected += read(5);
        self.rows += rows;
        self.peak = self.peak.max(read(2));
        self.statements += proposals;
        self.maximum = self.maximum.max(events);
        self.inspected += read(4);
    }

    fn publish(&self, w: World) {
        let fields = [
            self.turns,
            self.work,
            self.pairs,
            self.meetings,
            self.meals,
            self.events,
            self.rejected,
            self.rows,
            self.peak,
            self.statements,
            self.maximum,
            self.inspected,
        ];
        for (i, value) in fields.into_iter().enumerate() {
            w.r.put(56 + i as u32, value)
        }
    }

    fn balances(&self, w: World) -> bool {
        let (mut cash, mut food, mut seats) = (0, 0, 0);
        for i in 0..w.homes {
            cash += w.r.get(home(i) + 1);
            food += w.r.get(home(i) + 2);
            seats += w.r.get(home(i));
        }
        cash == w.homes * w.option(17, 80)
            && food + self.meals == w.n * w.option(19, 30)
            && seats == w.n
    }
    fn census(&self, w: World) -> bool {
        let (mut days, mut work, mut visits) = (0, 0, 0);
        for i in 0..w.n {
            let p = person(i);
            days += w.r.get(p + 6) + w.r.get(p + 7) + w.r.get(p + 8);
            work += w.r.get(p + 6);
            visits += w.r.get(p + 10);
        }
        days == self.turns && work == self.work && visits == 2 * self.meetings
    }
}

/// Loans opened and repaid before the first day of this interval.
fn opening(w: World) -> [u32; 2] {
    if w.r.resuming() {
        [w.r.prior(53), w.r.prior(54)]
    } else {
        [lend(w), 0]
    }
}

pub(super) fn close(w: World) -> bool {
    let [opened, mut settled] = opening(w);
    w.r.put(53, opened);
    let mut totals = Totals::initial(w);
    for day in w.start..w.days {
        let overdue = if day < LOST_DAY { 0 } else { opened - settled };
        let paid = if day == LOST_DAY { collect(w) } else { 0 };
        settled += paid;
        totals.settle(w, day, overdue, paid);
    }
    w.r.put(54, settled);
    if !totals.balances(w) || !totals.census(w) {
        return false;
    }
    totals.publish(w);
    true
}
