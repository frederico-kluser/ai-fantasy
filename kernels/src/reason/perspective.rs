//! Estimate only statements the resident actually heard. Anonymous
//! evidence may support a frequency, but cannot identify a speaker.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Person {
    pub id: u32,
    pub at: u32,
    pub depth: u32,
    pub intelligence: u32,
    pub limit: u32,
    conflict: bool,
    scale: u32,
}
impl Person {
    pub fn read(c: &mut Call, id: u32, at: u32) -> Check<Self> {
        let (owner, cut) = (c.next()?, c.next()?);
        require(id == owner && at == cut, Fault::Denied)?;
        let trust = c.next()? as i32;
        let perceive = c.range(0, 10000)? as i32;
        let intelligence = c.range(0, 10000)?;
        let scale = 5000 + c.range(0, 10000)? / 2;
        let limit = c.next()?;
        require(
            trust.unsigned_abs() <= 10000 && (1..=LIMIT).contains(&limit),
            Fault::Invalid,
        )?;
        Ok(Self {
            id,
            at,
            depth: (intelligence / 2500).min(3),
            intelligence,
            limit,
            conflict: perceive - trust / 4 >= 6000,
            scale,
        })
    }
}
#[derive(Clone, Copy)]
pub(super) struct View {
    pub cues: List,
    pub topic: u32,
    pub accepted: u32,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Estimates {
    pub rows: [[u32; 5]; 2],
    pub n: usize,
    pub story: u32,
}
impl Estimates {
    pub fn uncertain(self) -> bool {
        self.n > 0 && self.rows[0][3] == NONE
    }
    pub fn write(self, c: &mut Call) -> Check {
        c.put(self.n as u32)?;
        for &r in &self.rows[..self.n] {
            c.emit(r)?
        }
        Ok(())
    }
}
impl View {
    pub fn get(self, i: u32, k: u32) -> u32 {
        self.cues.at(i, k + u32::from(self.topic != 0))
    }
    pub fn matching(self) -> impl Iterator<Item = u32> {
        (0..self.cues.n).filter(move |&i| self.topic == 0 || self.cues.at(i, 0) == self.topic)
    }
    pub fn validate(self, at: u32) -> Check {
        require(self.matching().count() <= 16, Fault::Capacity)?;
        for i in self.matching() {
            require(
                self.get(i, 4) <= at && self.get(i, 5) <= 10000,
                Fault::Denied,
            )?;
            require(
                self.get(i, 1) <= 1 && self.get(i, 0) != NONE,
                Fault::Invalid,
            )?
        }
        Ok(())
    }
    fn says(self, person: Person, speaker: u32) -> Attempt<Estimates> {
        let mut version = NONE;
        let mut peak = 0;
        for i in self.matching() {
            if self.get(i, 1) != 1 || self.get(i, 3) != speaker {
                continue;
            }
            if version != NONE && version != self.get(i, 0) {
                return Err(2);
            }
            version = self.get(i, 0);
            peak = peak.max(self.get(i, 5))
        }
        if version == NONE {
            return Err(1);
        }
        let doubt = person.conflict && self.accepted != NONE && self.accepted != version;
        let attributed = if doubt { NONE } else { version };
        let first = [
            speaker,
            1,
            u32::from(doubt),
            attributed,
            peak * person.scale / 10000,
        ];
        Ok(Estimates {
            rows: [first, [0; 5]],
            n: 1,
            story: version,
        })
    }
    fn nested(self, p: Person, subject: u32, seen: &mut Estimates) -> Attempt<()> {
        if seen.n == 2 {
            return Err(1);
        }
        let first = seen.rows[0];
        let listener = subject == p.id;
        let confidence = if listener {
            first[4]
        } else {
            let i = self
                .matching()
                .find(|&i| {
                    self.get(i, 1) == 1 && self.get(i, 3) == first[0] && self.get(i, 2) == subject
                })
                .ok_or(1u32)?;
            self.get(i, 5) * p.scale / 10000
        };
        seen.rows[1] = [
            subject,
            2,
            if listener { 2 } else { 3 },
            seen.story,
            confidence * 7500 / 10000,
        ];
        seen.n = 2;
        Ok(())
    }
    pub fn follow(self, p: Person, path: u32, b: &mut Budget) -> Attempt<Estimates> {
        let mut seen = Estimates::default();
        for i in 0..3 {
            let code = path >> (10 * i) & 1023;
            if code == 0 {
                break;
            }
            if i >= p.depth {
                return Err(3);
            }
            b.take(0)?;
            let subject = code - 1;
            if seen.rows[..seen.n].iter().any(|r| r[0] == subject) {
                return Err(5);
            }
            if i == 0 {
                seen = self.says(p, subject)?
            } else {
                self.nested(p, subject, &mut seen)?
            }
        }
        if seen.n == 0 { Err(1) } else { Ok(seen) }
    }
}
