use super::{Desk, Plan, topic_at};
use crate::{
    persuasion::fixed,
    rules::{Check, Fault, NONE},
    utterance::Topic,
    verbs::ACTS,
};

impl Desk {
    // Sort by obligation ID, preserving the order of equal keys.
    pub(super) fn order(&self) {
        let s = self.s;
        let t = s.book.debts;
        let mut n = 0;
        for i in 0..t.n {
            if t.at(i, 0) != self.a.id {
                continue;
            }
            let mut k = n;
            while k > 0 {
                let previous = s.get(11772 + k - 1);
                if t.at(previous, 2) <= t.at(i, 2) {
                    break;
                }
                s.put(11772 + k, previous);
                k -= 1
            }
            s.put(11772 + k, i);
            n += 1
        }
        s.put(11900, n)
    }
    pub(super) fn silent(&self, start: u32) -> Check {
        let plan = Plan {
            desk: self,
            start,
            id: 9,
            shout: false,
            answer: false,
        };
        let t = plan.tones(14, 63)[0];
        plan.act(14, t, Topic { kind: 8, arg: NONE }, NONE)
    }
    pub(super) fn reply(&self, start: u32, j: u32) -> Check {
        let t = self.s.book.debts;
        let id = t.at(j, 1);
        let m = self.mask.m;
        if (m[0] | m[1]) & (1 << id) == 0 {
            return Ok(());
        }
        let shout = m[1] & (1 << id) != 0;
        let plan = Plan {
            desk: self,
            start,
            id,
            shout,
            answer: true,
        };
        let topic = Topic {
            kind: t.at(j, 4),
            arg: t.at(j, 5),
        };
        match t.at(j, 3) {
            2 => plan.ask(topic),
            6 => plan.defend(topic),
            7..=10 => plan.request(t.at(j, 2), topic),
            _ => Ok(()),
        }
    }
}
impl Plan<'_> {
    fn all(&self, act: u32, topic: Topic, lie: bool) -> Check {
        for t in self.tones(act, 63) {
            self.act(act, t.untrue(lie), topic, NONE)?
        }
        Ok(())
    }
    fn ask(&self, topic: Topic) -> Check {
        let s = self.desk.s;
        let fits = ACTS[3][5] & (1 << topic.kind) != 0;
        let private = topic.kind != 4 || self.secret();
        let i = s.book.index(topic.arg);
        let known =
            !(3..=5).contains(&topic.kind) || i != NONE && s.details(s.known(self.desk.a.id, i));
        if fits && known && private {
            self.all(3, topic, false)?
        }
        self.all(12, topic, false)
    }
    fn defend(&self, topic: Topic) -> Check {
        let s = self.desk.s;
        let mut lie = false;
        if (3..=5).contains(&topic.kind) {
            self.all(
                9,
                Topic {
                    kind: 3,
                    arg: topic.arg,
                },
                false,
            )?;
            let i = s.book.index(topic.arg);
            lie = i != NONE && s.book.facts.at(i, 5) & (1 << self.desk.a.id) != 0
        }
        self.all(12, topic, lie)?;
        if s.get(topic_at(self.id, 6)) != 0 {
            self.all(6, self.topic(6, 0), false)?
        }
        Ok(())
    }
    fn request(&self, fact: u32, topic: Topic) -> Check {
        let t = self.desk.s.book.bands;
        let j = (0..t.n)
            .find(|&i| t.at(i, 0) == fact && t.at(i, 1) == self.desk.a.id)
            .ok_or(Fault::Missing)?;
        let [act, allowed, intensity] = fixed(t.at(j, 2));
        let t = self.tones(act, allowed)[0].fixed(intensity);
        self.act(act, t, topic, NONE)
    }
}
