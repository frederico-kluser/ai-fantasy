//! Belief changes precede contact controls, then speech and decisions.
//! Sorting uses only semantic keys; duplicate news cannot authorize a second payment.
use super::*;
type Event = [u32; 5];
struct History {
    events: [Event; EVENTS],
    count: usize,
}
impl History {
    fn add(&mut self, e: Event) {
        let mut j = self.count;
        while j > 0 && e < self.events[j - 1] {
            self.events[j] = self.events[j - 1];
            j -= 1
        }
        self.events[j] = e;
        self.count += 1
    }
    fn insert(&mut self, b: &Book) -> Check {
        for i in 0..b.reviews.n {
            let t = b.reviews;
            if b.visible(t.at(i, 1)) {
                self.add([t.at(i, 1), 0, t.at(i, 0), 0, i])
            }
        }
        for i in 0..b.notices.n {
            if let Some(e) = b.notice(i) {
                self.add(e)
            }
        }
        for i in 0..b.hearings.n {
            if let Some(e) = b.hearing(i)? {
                self.add(e)
            }
        }
        Ok(())
    }
}
impl Book {
    fn visible(&self, t: u32) -> bool {
        t >= self.since && t <= self.cut
    }
    fn notice(&self, i: u32) -> Option<Event> {
        let n = |k| self.notices.at(i, k);
        let (at, flag) = (n(0), n(8));
        if !self.visible(at) || n(1) < self.since || n(1) > at || n(2) != self.owner {
            return None;
        }
        if (n(3), n(4), n(5), n(6), n(7)) != (1, 0, 0, 4, 4) {
            return None;
        }
        if !(CLOSE..=RECEIPT).contains(&flag) || n(9) != self.other {
            return None;
        }
        if n(10) == NONE || n(11) == NONE || n(1) != at && flag != RECEIPT {
            return None;
        }
        Some([at, if flag <= MEDIATOR { 1 } else { flag }, n(10), n(11), i])
    }
    fn hearing(&self, i: u32) -> Check<Option<Event>> {
        let t = self.hearings;
        let valid = |i| self.visible(t.at(i, 2)) && t.at(i, 3) == 0 && t.at(i, 7) != NONE;
        if !valid(i) {
            return Ok(None);
        }
        let pair = |i| (t.at(i, 0), t.at(i, 1));
        for j in 0..i {
            if valid(j) && pair(j) == pair(i) {
                require((2..13).all(|k| t.at(i, k) == t.at(j, k)), Fault::Conflict)?;
                return Ok(None);
            }
        }
        Ok(Some([t.at(i, 2), 2, t.at(i, 0), t.at(i, 1), i]))
    }
    fn contact(&mut self, i: u32, prev: Option<u32>) -> Check {
        let t = self.notices;
        let (flag, id) = (t.at(i, 8), t.at(i, 11));
        if let Some(j) = prev {
            require((8..12).all(|k| t.at(i, k) == t.at(j, k)), Fault::Conflict)?
        }
        require(t.at(i, 10) == 0, Fault::Conflict)?;
        if flag == MEDIATOR {
            require(id != self.owner && id != self.other, Fault::Conflict)?;
            self.contact = 2;
            self.mediator = id
        } else {
            require(id == 0, Fault::Conflict)?;
            self.contact = u32::from(flag != OPEN);
            self.mediator = NONE
        }
        self.mediated = NONE;
        Ok(())
    }
    fn forgive(&mut self, key: u32, code: u32, at: u32) {
        let Some(j) = find(self.topics, key) else {
            return;
        };
        let d = &mut self.disputes[j];
        if code == 0 && d.debt != 0 && d.forgiven == NONE {
            d.forgiven = at
        }
    }
    #[inline(never)]
    pub(super) fn replay(&mut self) -> Check {
        let mut h = History {
            events: [[0; 5]; EVENTS],
            count: 0,
        };
        h.insert(self)?;
        let mut last = None;
        for &[at, priority, key, code, i] in &h.events[..h.count] {
            match priority {
                0 => self.revise(i)?,
                1 => {
                    self.contact(i, last.filter(|&j| self.notices.at(j, 0) == at))?;
                    last = Some(i)
                }
                2 => self.hear(i)?,
                ACCEPT | REFUSE => self.answer(i)?,
                FORGIVE => self.forgive(key, code, at),
                RECEIPT => self.settle(i),
                _ => return Err(Fault::Conflict),
            }
        }
        Ok(())
    }
}
