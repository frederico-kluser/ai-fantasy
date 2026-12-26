use super::{Desk, Plan, SLOTS, WORDS};
use crate::{
    rules::{Call, Check, Fault, NONE, require},
    utterance::{Label, Topic},
};
fn encode(l: Label, answer: bool) -> u32 {
    l.act
        | (l.tone << 5)
        | (l.topic.kind << 8)
        | (l.volume << 12)
        | ((l.lie as u32) << 14)
        | ((answer as u32) << 15)
        | (l.object.wrapping_add(1) << 16)
        | (l.blamed.wrapping_add(1) << 20)
}
impl Plan<'_> {
    pub(super) fn push(&self, l: Label) -> Check {
        let s = self.desk.s;
        let n = s.get(self.start);
        require(n < 32, Fault::Capacity)?;
        let at = self.start + 4 + 4 * n;
        s.put(at, encode(l, self.answer));
        s.put(at + 1, l.targets);
        s.put(at + 2, l.topic.arg);
        s.put(at + 3, l.intensity);
        s.put(self.start, n + 1);
        Ok(())
    }
}
impl Desk {
    #[inline(never)]
    fn write(&self, c: &Call, src: u32, output: u32) {
        let s = self.s;
        let x = s.get(src);
        let l = Label {
            act: x & 31,
            tone: (x >> 5) & 7,
            targets: s.get(src + 1),
            topic: Topic {
                kind: (x >> 8) & 15,
                arg: s.get(src + 2),
            },
            intensity: s.get(src + 3),
            volume: (x >> 12) & 3,
            lie: (x >> 14) & 1 != 0,
            object: ((x >> 16) & 15).wrapping_sub(1),
            cell: NONE,
            blamed: (x >> 20).wrapping_sub(1),
        };
        for (i, v) in l.words().into_iter().enumerate() {
            c.fill(output + i as u32, v)
        }
        c.fill(output + 11, (x >> 15) & 1)
    }
    fn offsets(&self, slots: u32) {
        let mut n = 0;
        for i in 0..slots {
            let start = SLOTS + i * WORDS;
            let why = self.s.get(start + 1);
            if why != 0 {
                self.s.put(11901, why);
                return;
            }
            self.s.put(start + 2, n);
            n += self.s.get(start)
        }
        self.s.put(11902, n)
    }
    pub(super) fn publish(&self, c: &mut Call, slots: u32) -> Check {
        let r = c.team();
        if r.lane == 0 {
            self.offsets(slots)
        }
        r.sync();
        if let Some(err) = Fault::decode(self.s.get(11901)) {
            return Err(err);
        }
        let n = self.s.get(11902);
        require(n <= 2048, Fault::Capacity)?;
        let at = c.reserve(1 + 12 * n)?;
        if r.lane == 0 {
            c.fill(at, n)
        }
        let mut i = r.lane;
        while i < slots {
            let p = SLOTS + i * WORDS;
            let start = at + 1 + 12 * self.s.get(p + 2);
            for j in 0..self.s.get(p) {
                self.write(c, p + 4 + 4 * j, start + 12 * j)
            }
            i += r.width
        }
        Ok(())
    }
}
