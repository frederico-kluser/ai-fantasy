//! Expand possible responses independently. One slot for each act and
//! listener, or one per pending debt. Only the exclusive prefix sum
//! determines publication order. No preference depends on lane ID.
mod emit;
mod offer;
mod read;
mod reply;

use crate::{
    people::{Actor, MOOD},
    rules::{Call, Check, Fault, NONE, Rule, require},
    scene::Scene,
    utterance::Topic,
};

const TOPICS: u32 = 9600;
const SLOTS: u32 = 12000;
const WORDS: u32 = 132;

fn topic_at(id: u32, act: u32) -> u32 {
    TOPICS + 16 + ((id * 11 + act) * 21)
}
struct Mask {
    m: [u32; 8],
    ready: u32,
    fact: u32,
    benefit: u32,
    offers: u32,
}
struct Desk {
    s: Scene,
    a: Actor,
    mask: Mask,
}
struct Plan<'a> {
    desk: &'a Desk,
    start: u32,
    id: u32,
    shout: bool,
    answer: bool,
}
impl Desk {
    fn assign(&self, slot: u32, owed: u32) -> Check {
        let start = SLOTS + slot * WORDS;
        if owed != 0 {
            if slot == owed {
                return self.silent(start);
            }
            return self.reply(start, self.s.get(11900 - 128 + slot));
        }
        let (act, id) = (slot / 9, slot % 9);
        if act == 14 && id == 8 {
            return self.silent(start);
        }
        if !self.permit(act, id) {
            return Ok(());
        }
        let shout = act < 11 && id < 8 && self.mask.m[1] & (1 << id) != 0;
        let plan = Plan {
            desk: self,
            start,
            id,
            shout,
            answer: false,
        };
        plan.offer(act)
    }
    fn permit(&self, act: u32, id: u32) -> bool {
        let m = self.mask.m;
        if id == 8 {
            return m[0].count_ones() > 1
                && matches!(act, 0 | 1 | 3)
                && (act != 0 || m[0] & m[6] == 0);
        }
        if id == self.a.id || !self.s.here(id) {
            return false;
        }
        let bit = 1 << id;
        match act {
            16 => m[4] & bit != 0,
            17 => m[2] & bit != 0,
            19 => m[3] & bit != 0,
            0..=10 if (m[0] | m[1]) & bit == 0 => false,
            0 => m[6] & bit == 0,
            9 => self.a.get(MOOD + 7) >= 2000 || m[7] & bit != 0,
            1..=10 => true,
            _ => false,
        }
    }
    fn prepare(&self) -> u32 {
        let r = self.s.people.r;
        if r.lane == 0 {
            self.order()
        }
        r.sync();
        let owed = self.s.get(11900);
        let slots = if owed == 0 { 180 } else { owed + 1 };
        let mut i = r.lane;
        while i < slots {
            let error = self.assign(i, owed).err().map_or(0, |e| e as u32);
            self.s.put(SLOTS + i * WORDS + 1, error);
            i += r.width
        }
        r.sync();
        slots
    }
}
impl Plan<'_> {
    fn one(&self) -> u32 {
        if self.id < 8 {
            1 << self.id
        } else if self.id == 8 {
            NONE
        } else {
            0
        }
    }
    fn heard(&self) -> u32 {
        if self.id == 8 {
            self.desk.mask.m[0]
        } else {
            self.one()
        }
    }
    fn topic(&self, act: u32, i: u32) -> Topic {
        let p = topic_at(self.id, act) + 1 + 2 * i;
        Topic {
            kind: self.desk.s.get(p),
            arg: self.desk.s.get(p + 1),
        }
    }
}
pub(crate) fn apply(rule: Rule, c: &mut Call) -> Check {
    require(rule == Rule::Candidates, Fault::Unknown)?;
    let desk = Desk::read(c)?;
    let n = desk.prepare();
    desk.publish(c, n)
}
