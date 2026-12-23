//! PSI-07. Proposals use the routine scheduler and the same reservations.
//! A hidden option has no private score and no refusal entry.
use super::{
    routine::{Day, MAX, Offer},
    schedule::Schedule,
    tastes::History,
    wages::Book,
    *,
};
#[derive(Clone, Copy, Default)]
pub(super) struct Activity {
    pub o: Offer,
    pub kind: u32,
    pub subject: u32,
    variation: u32,
}
impl Activity {
    pub fn read(l: List, i: u32, from: u32, to: u32) -> Check<Self> {
        let r = |k| l.at(i, k);
        let (kind, subject) = (r(2), r(3));
        require(from < to && kind <= 2, Fault::Invalid)?;
        require(kind != 0 || subject == 0, Fault::Invalid)?;
        require(kind != 2 || subject < 32, Fault::Invalid)?;
        let o = Offer {
            id: r(0),
            p: r(1),
            activity: 3,
            from,
            to,
            pay: to,
            op: NONE,
            friend: if kind == 2 { subject } else { NONE },
            accepted: r(5),
            meeting: r(6),
            ..Offer::default()
        };
        require((kind == 2) == (o.meeting != NONE), Fault::Invalid)?;
        Ok(Self {
            o,
            kind,
            subject,
            variation: r(4),
        })
    }
    pub fn variant(self) -> u32 {
        if self.kind == 1 {
            self.variation
        } else {
            self.o.p
        }
    }
    pub fn proven(self, d: &Day) -> bool {
        let o = self.o;
        let present = d.spans().any(|s| {
            (s.id, s.who, s.kind, s.p, s.from, s.to) == (o.id, d.id, 3, o.p, o.from, o.to)
        });
        if !present || self.kind != 2 {
            return present;
        }
        let attendees = (1 << d.id) | (1 << o.friend);
        o.accepted == 1
            && d.companion_present(o)
            && d.spans().any(|s| {
                (s.id, s.who, s.kind, s.p, s.from, s.to)
                    == (o.meeting, attendees, 6, o.p, o.from, o.to)
            })
    }
}
struct Window {
    from: u32,
    until: u32,
    budget: u32,
    boredom: u32,
    alone: u32,
    retained: u32,
    bonds: List,
}
impl Window {
    fn read(c: &mut Call, d: &Day) -> Check<Self> {
        let from = c.range(d.start, d.end - 1)?;
        let until = c.range(from + 1, d.end)?;
        let budget = c.next()?;
        let boredom = c.range(0, 10000)?;
        let alone = c.range(0, 10000)?;
        let retained = 10000 - 2 * c.range(0, 10000)?.saturating_sub(5000);
        require(
            d.cooldown == 0 && c.next()? == d.id && c.next()? <= from,
            Fault::Denied,
        )?;
        let bonds = c.table(4)?;
        for i in 0..bonds.n {
            require((1..=3).all(|j| bonds.at(i, j) <= 10000), Fault::Range)?;
            require(
                !(0..i).any(|j| bonds.at(j, 0) == bonds.at(i, 0)),
                Fault::Duplicate,
            )?
        }
        Ok(Self {
            from,
            until,
            budget,
            boredom,
            alone,
            retained,
            bonds,
        })
    }
    fn friend(&self, a: Activity) -> u32 {
        if a.kind != 2 {
            return 0;
        }
        let b = self.bonds;
        let Some(i) = (0..b.n).find(|&i| b.at(i, 0) == a.subject) else {
            return 0;
        };
        (b.at(i, 1) + b.at(i, 2)).saturating_sub(b.at(i, 3)) / 2
    }
    fn weight(&self, amount: u32, rate: u32, weight: u32) -> u32 {
        (amount * rate / 10000) * (weight * self.retained / 10000) / 10000
    }
    fn appraise(&self, a: Activity, prior: &History) -> [u32; 8] {
        let taste = prior.taste(a);
        let pleasure = taste.pleasure(a);
        let friend = self.friend(a);
        let price = a.o.amount;
        let relief =
            self.weight(self.boredom, pleasure, 6000) + self.weight(self.alone, friend, 4000);
        let score = relief as i32 - price.min(10000) as i32;
        [
            a.o.id,
            taste.interest,
            pleasure,
            friend,
            taste.skill(),
            price,
            relief,
            score as u32,
        ]
    }
    fn offers(&self, l: List, d: &Day, b: &Book, rows: &mut [Activity; MAX]) -> Check<usize> {
        let mut n = 0;
        for i in 0..l.n {
            let mut a = Activity::read(l, i, self.from, self.until)?;
            a.o.op = l.at(i, 7);
            a.o.other = l.at(i, 8);
            a.o.amount = l.at(i, 9);
            require(a.kind != 0 || a.o.amount == 0, Fault::Invalid)?;
            if !a.o.known(d)? {
                continue;
            }
            b.check(d, a.o)?;
            require(
                !rows[..n].iter().any(|r| a.o.overlaps(r.o)),
                Fault::Duplicate,
            )?;
            require(n < MAX, Fault::Capacity)?;
            let mut j = n;
            while j != 0 && rows[j - 1].o.id > a.o.id {
                rows[j] = rows[j - 1];
                j -= 1
            }
            rows[j] = a;
            n += 1
        }
        Ok(n)
    }
}
#[derive(Default)]
struct Menu {
    rejected: [[u32; 2]; MAX],
    bad: usize,
    options: [[u32; 8]; MAX],
    n: usize,
    pick: Option<Activity>,
    score: i32,
}
impl Menu {
    fn consider(&mut self, a: Activity, why: u32, w: &Window, h: &History) {
        if why != 0 {
            self.rejected[self.bad] = [a.o.id, why];
            self.bad += 1;
            return;
        }
        let v = w.appraise(a, h);
        self.options[self.n] = v;
        self.n += 1;
        if v[7] as i32 > self.score {
            self.pick = Some(a);
            self.score = v[7] as i32
        }
    }
    fn write(&self, c: &mut Call, h: &History) -> Check {
        c.put(self.pick.map_or(NONE, |a| a.o.id))?;
        c.emit(h.seal())?;
        c.put(self.bad as u32)?;
        for &r in &self.rejected[..self.bad] {
            c.emit(r)?
        }
        c.put(self.n as u32)?;
        for &r in &self.options[..self.n] {
            c.emit(r)?
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let d = Day::read(c)?;
    let mut s = Schedule::default();
    s.open(&d)?;
    let mut b = Book::default();
    b.open(&d, c)?;
    let w = Window::read(c, &d)?;
    let mut h = History::restore(c, &d, w.from)?;
    let mut menu = Menu::default();
    let mut rows = [Activity::default(); MAX];
    let n = w.offers(c.table(10)?, &d, &b, &mut rows)?;
    for &a in &rows[..n] {
        let mut why = s.refuse(&d, a.o);
        if why == 0 && a.o.amount != 0 {
            why = b.preview(&d, Some(a.o))
        }
        if why == 0 && a.o.amount > w.budget {
            why = 15
        }
        menu.consider(a, why, &w, &h)
    }
    menu.write(c, &h)?;
    if let Some(a) = menu.pick {
        s.accept(a.o)?;
        b.post(&d, a.o)?
    }
    s.close()?;
    c.emit(s.seconds)?;
    b.write(c, &d)?;
    h.finish(c, &d, menu.pick)
}
