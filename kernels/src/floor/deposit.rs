//! Convert a decision, its emissions and exits into absolute archive
//! facts. Only listeners at emission receive news. Readers and subjects
//! of the five canonical attributes follow the temporal event's kind.
use crate::{
    rules::{Call, Check, Fault, List, NONE, require},
    verbs::ACTS,
};

struct Place {
    id: u32,
    at: u32,
    attention: u32,
    cast: u32,
}
impl Place {
    fn read(c: &mut Call) -> Check<Self> {
        require(c.next()? == 1, Fault::Invalid)?;
        let _meeting = c.range(0, NONE - 1)?;
        let id = c.range(0, NONE - 1)?;
        let at = c.range(0, NONE - 1)?;
        let attention = c.range(1, NONE)?;
        let present = c.next()?;
        let cast = c.next()?;
        let mut rest = attention;
        for _ in 0..8 {
            if rest == 0 {
                break;
            }
            rest &= rest - 1
        }
        require(
            cast == attention ^ rest && c.next()? == rest,
            Fault::Conflict,
        )?;
        require(c.next()? == present & !attention, Fault::Conflict)?;
        require(attention & !(c.next()? & present) == 0, Fault::Conflict)?;
        Ok(Self {
            id,
            at,
            attention,
            cast,
        })
    }
    fn resident(&self, actor: u32) -> Check<u32> {
        let mut mask = self.cast;
        require(actor < mask.count_ones(), Fault::Missing)?;
        for _ in 0..actor {
            mask &= mask - 1
        }
        Ok(mask.trailing_zeros())
    }
}
struct Period {
    start: u32,
    end: u32,
    carry: u32,
    done: u32,
    cancelled: u32,
    urgency: u32,
    events: List,
}
impl Period {
    fn read(c: &mut Call, opening: u32) -> Check<Self> {
        let start = c.range(0, NONE - 1)?;
        let end = c.range(0, NONE - 1)?;
        let carry = c.next()?;
        let done = c.range(0, 6)?;
        let cancelled = c.range(0, 6 - done)?;
        let urgency = c.next()?;
        let interrupted = urgency != NONE;
        require(interrupted == (cancelled != 0), Fault::Conflict)?;
        let seconds = end.checked_sub(start).ok_or(Fault::Time)?;
        require(opening <= start && seconds / 5 == done, Fault::Time)?;
        require(interrupted || seconds % 5 == 0, Fault::Time)?;
        let events = c.table(5)?;
        require(events.n <= 64, Fault::Capacity)?;
        let result = Self {
            start,
            end,
            carry,
            done,
            cancelled,
            urgency,
            events,
        };
        result.validate()?;
        Ok(result)
    }
    fn validate(&self) -> Check {
        let mut prior = None;
        let mut first = NONE;
        for i in 0..self.events.n {
            let event = self.events.fields(i);
            super::window::moment(event)?;
            let [at, id, kind, _, _] = event;
            require(
                at >= self.start && (at < self.end || self.urgency != NONE && at == self.end),
                Fault::Time,
            )?;
            require(prior.is_none_or(|last| last < (at, id)), Fault::Conflict)?;
            prior = Some((at, id));
            if kind == 1 && first == NONE {
                require(at == self.end, Fault::Time)?;
                first = id
            }
        }
        require(first == self.urgency, Fault::Conflict)
    }
}

struct Book {
    place: Place,
    period: Period,
    initial: u32,
    next: u32,
    first_news: u32,
    tick: u32,
    cursor: u32,
    recipients: [[u32; 2]; 8],
    copies: u32,
}
impl Book {
    fn read(c: &mut Call) -> Check<Self> {
        let place = Place::read(c)?;
        let initial = c.next()?;
        let first_news = c.next()?;
        let tick = c.next()?;
        require(
            initial != NONE && first_news != NONE && tick != NONE,
            Fault::Time,
        )?;
        let period = Period::read(c, place.at)?;
        Ok(Self {
            place,
            period,
            initial,
            next: initial,
            first_news,
            tick,
            cursor: 0,
            recipients: [[0; 2]; 8],
            copies: 0,
        })
    }
    #[inline(never)]
    fn record(
        &mut self,
        c: &mut Call,
        header: [u32; 5],
        values: [u32; 5],
        source: [u32; 3],
    ) -> Check {
        let id = self.next;
        self.next = id
            .checked_add(1)
            .filter(|&n| n != NONE)
            .ok_or(Fault::Time)?;
        c.put(id)?;
        c.emit(header)?;
        c.emit(values)?;
        c.emit(source)
    }
    fn charge(&mut self, c: &mut Call, e: [u32; 5]) -> Check {
        let [at, id, _, who, amount] = e;
        self.record(
            c,
            [3, at, at, NONE, 1 << who],
            [amount, NONE, NONE, id, NONE],
            [3, id, NONE],
        )
    }
    fn external(&mut self, c: &mut Call, e: [u32; 5]) -> Check {
        let [at, id, kind, who, _] = e;
        let p = self.place.id;
        let mut readers = self.place.attention;
        let fields = match kind {
            0 => {
                readers |= 1 << who;
                [NONE, NONE, NONE, id, p]
            }
            2 => return self.charge(c, e),
            _ if id == self.period.urgency => [
                self.period.done,
                self.period.cancelled,
                NONE,
                self.period.carry,
                p,
            ],
            _ => [0, 0, NONE, 0, p],
        };
        self.record(c, [1, at, at, NONE, readers], fields, [3, id, NONE])
    }
    fn through(&mut self, c: &mut Call, limit: u32) -> Check {
        while self.cursor < self.period.events.n {
            let e = self.period.events.fields(self.cursor);
            if e[0] >= limit {
                break;
            }
            self.external(c, e)?;
            self.cursor += 1
        }
        Ok(())
    }
    fn left(&mut self, c: &mut Call, event: List) -> Check {
        require(event.n == 4, Fault::Invalid)?;
        let (tick, actor) = (event.at(1, 0), event.at(2, 0));
        self.place.resident(actor)?;
        let index = tick.checked_sub(self.tick).ok_or(Fault::Time)?;
        require(index < self.period.done, Fault::Time)?;
        let start = self.period.start + index * 5;
        self.through(c, start + 5)?;
        self.record(
            c,
            [1, start, start + 5, NONE, self.place.attention],
            [NONE, NONE, NONE, tick, self.place.id],
            [2, actor, tick],
        )
    }
    fn silent(&mut self, c: &mut Call, event: List) -> Check {
        require(event.n == 3 && event.at(1, 0) == self.tick, Fault::Invalid)?;
        let start = self.period.start;
        let end = start.checked_add(5).ok_or(Fault::Time)?;
        let n = event.at(2, 0);
        self.record(
            c,
            [2, start, end, NONE, self.place.attention],
            [NONE, n, NONE, 5, self.place.id],
            [1, n, self.tick],
        )
    }
    fn recipients(&mut self, record: List, author: u32, n: u32) -> Check<u32> {
        let heard = |j| record.at(19 + 5 * j, 0);
        let mut group = 0;
        if !(0..n).any(|j| heard(j) == author) {
            let resident = self.place.resident(author)?;
            self.recipients[0] = [resident, 0];
            self.copies = 1;
            group = 1 << resident
        }
        for i in 0..n {
            let resident = self.place.resident(heard(i))?;
            let kind = record.at(20 + 5 * i, 0);
            require(kind < 4, Fault::Range)?;
            if group & (1 << resident) == 0 {
                require(self.copies < 8, Fault::Capacity)?;
                self.recipients[self.copies as usize] = [resident, kind];
                group |= 1 << resident;
                self.copies += 1
            }
        }
        Ok(group)
    }
    fn act(&mut self, c: &mut Call, event: List) -> Check {
        require(event.n >= 19, Fault::Invalid)?;
        let v = |i| event.at(i, 0);
        let (act, ticks, n) = (v(4), v(16), v(18));
        require(
            n <= 8 && event.n == 19 + 5 * n && v(1) == self.tick,
            Fault::Invalid,
        )?;
        let speech = ACTS.get(act as usize).ok_or(Fault::Range)?[0];
        let resident = self.place.resident(v(3))?;
        let readers = self.recipients(event, v(3), n)?;
        let at = self.period.start;
        self.record(
            c,
            [1 - speech, at, at, resident, readers],
            [ticks, n, speech, act, self.place.id],
            [0, v(2), self.tick],
        )
    }
    fn output(&mut self, c: &mut Call) -> Check {
        let first = c.reserve(3)?;
        let events = c.range(0, 1024)?;
        for index in 0..events {
            let event = c.table(1)?;
            require(event.n >= 2, Fault::Invalid)?;
            match event.at(0, 0) {
                0 if index == 0 => self.act(c, event)?,
                5 if index == 0 => self.silent(c, event)?,
                4 => self.left(c, event)?,
                1..=3 | 6 => (),
                _ => return Err(Fault::Invalid),
            }
        }
        self.through(c, NONE)?;
        let tail = self
            .first_news
            .checked_add(self.copies)
            .filter(|&n| n != NONE)
            .ok_or(Fault::Time)?;
        c.fill(first, self.next);
        c.fill(first + 1, tail);
        c.fill(first + 2, self.next - self.initial);
        c.put(self.copies)?;
        for i in 0..self.copies {
            let [who, kind] = self.recipients[i as usize];
            c.emit([
                self.first_news + i,
                self.initial,
                who,
                kind,
                self.period.start,
            ])?
        }
        Ok(())
    }
}

pub(super) fn run(c: &mut Call) -> Check {
    if c.team().lane != 0 {
        return Ok(());
    }
    Book::read(c)?.output(c)
}
