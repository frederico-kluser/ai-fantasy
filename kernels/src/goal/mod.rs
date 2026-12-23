//! MEN-02. A diary belongs to one observer. Its prefix is replayed by
//! one lane, so two uses of the same second or coin are never admitted.
mod calendar;
mod cost;
mod lifecycle;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use calendar::Frame;
use cost::Choices;
const GOALS: usize = 16;
const BOOKS: usize = 12;
const HISTORY: usize = 40;
const EMPTY: u32 = i32::MIN as u32;
#[derive(Clone, Copy, Default)]
struct Status {
    blocker: u32,
    reason: u32,
    end: u32,
}
struct Diary {
    owner: u32,
    residents: u32,
    news: List,
    plans: List,
    changes: List,
    state: [Status; GOALS],
    opened: u32,
    changed: u32,
    events: [[u32; 5]; HISTORY],
    log: usize,
    books: [[u32; 6]; BOOKS],
    n: usize,
    terms: [[u32; 3]; 32],
    terms_n: usize,
}
fn canonical(l: List) -> Check {
    for i in 0..l.n {
        let key = |j| (l.at(j, 1), l.at(j, 0));
        require(l.at(i, 0) > 0 && l.at(i, 2) > 0, Fault::Invalid)?;
        require(i == 0 || key(i - 1) < key(i), Fault::Invalid)?;
        require(!(0..i).any(|j| l.at(j, 2) == l.at(i, 2)), Fault::Invalid)?
    }
    Ok(())
}
impl Diary {
    fn read(c: &mut Call) -> Check<(Self, u32)> {
        let (owner, residents, at) = (c.next()?, c.next()?, c.next()?);
        require(owner < residents, Fault::Denied)?;
        let (news, plans, changes) = (c.table(3)?, c.table(9)?, c.table(5)?);
        require(plans.n <= GOALS as u32, Fault::Capacity)?;
        canonical(plans)?;
        canonical(changes)?;
        for i in 0..plans.n {
            require(
                !(0..changes.n).any(|j| changes.at(j, 2) == plans.at(i, 2)),
                Fault::Invalid,
            )?;
            require(
                !(0..i).any(|j| plans.at(j, 0) == plans.at(i, 0)),
                Fault::Invalid,
            )?
        }
        let d = Self {
            owner,
            residents,
            news,
            plans,
            changes,
            state: [Status::default(); GOALS],
            opened: 0,
            changed: 0,
            events: [[0; 5]; HISTORY],
            log: 0,
            books: [[0; 6]; BOOKS],
            n: 0,
            terms: [[0; 3]; 32],
            terms_n: 0,
        };
        Ok((d, at))
    }
    fn display(&self, c: &mut Call) -> Check {
        c.put(self.log as u32)?;
        for &event in &self.events[..self.log] {
            c.emit(event)?
        }
        c.put(self.n as u32)?;
        for &row in &self.books[..self.n] {
            c.emit(row)?
        }
        Ok(())
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(code == Rule::Goals, Fault::Unknown)?;
    let (mut diary, at) = Diary::read(c)?;
    let cuts = c.range(1, 16)?;
    let mut previous = None;
    for i in 0..cuts {
        let frame = Frame::read(c)?;
        require(
            previous.is_none_or(|t| frame.now > t) && frame.now <= at,
            Fault::Denied,
        )?;
        previous = Some(frame.now);
        frame.reconcile(&diary)?;
        diary.revise(frame.now)?;
        let choices = Choices::price(&mut diary, &frame)?;
        choices.reserve(&mut diary, &frame)?;
        if i + 1 == cuts {
            require(at == frame.now, Fault::Denied)?;
            require(
                diary.opened == diary.plans.n && diary.changed == diary.changes.n,
                Fault::Invalid,
            )?;
            return choices.write(c, &diary, &frame);
        }
    }
    Err(Fault::Denied)
}
