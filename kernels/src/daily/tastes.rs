//! Only verified leisure changes a taste. Canonical FNV-1a is the legacy
//! replay checksum, not an authority for access or ownership.
use super::{
    leisure::Activity,
    routine::{DAY, Day},
    *,
};
use crate::rules::Encoder;
const START: u64 = 0xcbf29ce484222325;
#[derive(Clone, Copy, Default)]
pub(super) struct Taste {
    kind: u32,
    subject: u32,
    variant: u32,
    end: u32,
    pub interest: u32,
    pleasure: u32,
    practice: u32,
}
impl Taste {
    pub fn skill(self) -> u32 {
        (self.practice / 60).min(10000)
    }
    pub fn pleasure(self, a: Activity) -> u32 {
        if self.end > 0 && self.variant == a.variant() && a.o.from - self.end < DAY {
            self.pleasure / 2
        } else {
            5000 + self.interest / 2
        }
    }
    fn learn(&mut self, a: Activity, practice: u32) -> Check {
        let pleasure = self.pleasure(a);
        let dist = pleasure as i32 - self.interest as i32;
        let increase = if dist.abs() < 4 {
            dist.signum()
        } else {
            dist / 4
        };
        self.interest = if pleasure < 1000 {
            0
        } else {
            (self.interest as i32 + increase) as u32
        };
        self.pleasure = pleasure;
        self.practice = self.practice.checked_add(practice).ok_or(Fault::Range)?;
        self.end = a.o.to;
        self.variant = a.variant();
        self.kind = a.kind;
        self.subject = a.subject;
        Ok(())
    }
}
fn encode(h: &mut Encoder, a: Activity, person: u32, practice: u32) {
    h.field(br#"{"eventId":"#, a.o.id);
    h.field(br#","from":"#, a.o.from);
    h.field(br#","place":"#, a.o.p);
    h.field(br#","practiceSeconds":"#, practice);
    h.text(br#","pursuit":{"#);
    match a.kind {
        0 => h.text(br#""kind":"WALK""#),
        1 => {
            h.field(br#""kind":"HOBBY","topic":"#, a.subject);
            h.field(br#","variation":"#, a.variant())
        }
        _ => {
            h.field(br#""accepted":true,"kind":"VISIT","meeting":"#, a.o.meeting);
            h.field(br#","resident":"#, a.subject)
        }
    }
    h.field(br#"},"resident":"#, person);
    h.field(br#","until":"#, a.o.to);
    h.byte(b'}')
}
pub(super) struct History {
    entries: [Taste; 25],
    n: usize,
    h: Encoder,
    count: u32,
}
impl History {
    fn index(&self, a: Activity) -> usize {
        self.entries[..self.n]
            .iter()
            .position(|x| (x.kind, x.subject) == (a.kind, a.subject))
            .unwrap_or(self.n)
    }
    pub fn taste(&self, a: Activity) -> Taste {
        self.entries.get(self.index(a)).copied().unwrap_or_default()
    }
    pub fn seal(&self) -> [u32; 2] {
        let mut h = Encoder(self.h.0);
        h.byte(b']');
        [h.0 as u32, (h.0 >> 32) as u32]
    }
    fn append(&mut self, a: Activity, id: u32, practice: u32) -> Check<[u32; 5]> {
        require(
            practice <= a.o.to - a.o.from && (practice == 0 || a.kind == 1),
            Fault::Invalid,
        )?;
        let i = self.index(a);
        require(i < self.entries.len(), Fault::Capacity)?;
        self.n = self.n.max(i + 1);
        let previous = self.entries[i];
        self.entries[i].learn(a, practice)?;
        if self.count > 0 {
            self.h.byte(b',')
        }
        encode(&mut self.h, a, id, practice);
        self.count += 1;
        let new = self.entries[i];
        Ok([
            a.o.id,
            previous.interest,
            new.interest,
            previous.skill(),
            new.skill(),
        ])
    }
    pub fn restore(c: &mut Call, d: &Day, cut: u32) -> Check<Self> {
        let expected = [c.next()?, c.next()?];
        let l = c.table(10)?;
        let mut log = Self {
            entries: [Taste::default(); 25],
            n: 0,
            h: Encoder(START),
            count: 0,
        };
        log.h.byte(b'[');
        let mut pending = (1 << l.n) - 1u32;
        let mut end = 0;
        while pending != 0 {
            let i = (0..l.n)
                .filter(|i| pending & (1 << i) != 0)
                .min_by_key(|&i| (l.at(i, 7), l.at(i, 0)))
                .ok_or(Fault::Missing)?;
            let a = Activity::read(l, i, l.at(i, 7), l.at(i, 8))?;
            require(
                a.o.from >= end && a.o.to <= cut && a.proven(d),
                Fault::Conflict,
            )?;
            log.append(a, d.id, l.at(i, 9))?;
            end = a.o.to;
            pending &= !(1 << i)
        }
        require(
            expected == log.seal() || (l.n == 0 && expected == [NONE; 2]),
            Fault::Conflict,
        )?;
        Ok(log)
    }
    pub fn finish(&mut self, c: &mut Call, d: &Day, selected: Option<Activity>) -> Check {
        let report = c.range(0, 1)?;
        c.put(report)?;
        if report != 0 {
            let a = selected.ok_or(Fault::Invalid)?;
            let proof = [c.next()?, c.next()?, c.next()?];
            require(proof == [d.id, a.o.id, a.o.to], Fault::Invalid)?;
            let change = self.append(a, d.id, c.next()?)?;
            c.emit(change)?;
            c.emit(self.seal())?
        }
        Ok(())
    }
}
