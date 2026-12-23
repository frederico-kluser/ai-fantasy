use super::{Plan, TOPICS, topic_at};
use crate::{
    people::MOOD,
    preference::Style,
    rules::{Check, NONE},
    utterance::{Label, Topic},
};
#[derive(Clone, Copy)]
pub(super) struct Tone {
    lie: bool,
    tone: u32,
    intensity: u32,
    rank: i32,
}
impl Tone {
    pub fn untrue(self, lie: bool) -> Self {
        Self { lie, ..self }
    }
    pub fn fixed(self, value: u32) -> Self {
        if value == NONE {
            self
        } else {
            Self {
                intensity: value,
                ..self
            }
        }
    }
}
impl Plan<'_> {
    #[inline(never)]
    pub(super) fn tones(&self, act: u32, allowed: u32) -> [Tone; 3] {
        let a = self.desk.a;
        let mut best = [Tone {
            lie: false,
            tone: NONE,
            intensity: 0,
            rank: i32::MIN,
        }; 3];
        for tone in 0..6 {
            if allowed & (1 << tone) == 0 {
                continue;
            }
            let style = Style { act, tone };
            let (emotion, intensity) = style.emotion(a);
            let rank = emotion + style.traits(a) + style.audience(a, self.heard());
            let mut next = Tone {
                lie: false,
                tone,
                intensity,
                rank,
            };
            for held in &mut best {
                if (held.rank, !held.tone) < (next.rank, !next.tone) {
                    core::mem::swap(held, &mut next)
                }
            }
        }
        best
    }
    fn blame(&self, topic: Topic) -> Option<u32> {
        if !(3..=5).contains(&topic.kind) {
            return None;
        }
        let (s, a) = (self.desk.s, self.desk.a);
        let i = s.book.index(topic.arg);
        if i == NONE {
            return None;
        }
        let m = s.known(a.id, i);
        if m == NONE {
            return None;
        }
        let offenders = s.offenders(m, i);
        let mut target = None;
        let mut highest = 2999;
        for id in 0..8 {
            if offenders & (1 << id) != 0 {
                if id == a.id || a.axis(id, 1) >= 6000 {
                    return Some(NONE);
                }
            } else if s.here(id) && id != a.id && a.axis(id, 6) > highest {
                target = Some(id);
                highest = a.axis(id, 6);
            }
        }
        target
    }
    fn variants(&self, label: Label) -> Check {
        self.push(label)?;
        if self.desk.a.effective(7) > -3000 || label.lie {
            return Ok(());
        }
        let blame = match label.act {
            9 => Some(NONE),
            8 if label.object == 6 => Some(NONE),
            3 => self.blame(label.topic),
            _ => None,
        };
        if let Some(blamed) = blame {
            self.push(Label {
                lie: true,
                blamed,
                ..label
            })?
        }
        Ok(())
    }
    #[inline(never)]
    pub(super) fn act(&self, act: u32, t: Tone, topic: Topic, object: u32) -> Check {
        let loud = self.shout || self.desk.a.get(MOOD + 3) >= 7000 && t.tone == 5;
        let private = act == 3 && topic.kind == 4;
        let label = Label {
            act,
            tone: t.tone,
            targets: self.one(),
            topic,
            intensity: t.intensity,
            volume: if private { 0 } else { 1 + loud as u32 },
            lie: t.lie,
            object,
            cell: NONE,
            blamed: NONE,
        };
        self.variants(label)
    }
    pub(super) fn secret(&self) -> bool {
        self.id < 8 && self.desk.mask.m[5] & (1 << self.id) != 0
    }
    fn objects(&self, act: u32, t: Tone, topic: Topic) -> Check {
        let q = &self.desk.mask;
        let mask = if act == 7 {
            self.desk.s.get(TOPICS + self.id)
        } else {
            q.offers
        };
        for object in 0..9 {
            if mask & (1 << object) != 0 {
                self.act(act, t, topic, object)?
            }
        }
        if act == 8 && q.ready & (1 << self.id) != 0 && q.benefit == self.id && mask & 1 == 0 {
            self.act(act, t, topic, 0)?
        }
        Ok(())
    }
    fn about(&self, act: u32, t: Tone) -> Check {
        let mask = &self.desk.mask;
        let mut clarify = matches!(act, 1 | 2) && mask.ready & (1 << self.id) != 0;
        let n = self.desk.s.get(topic_at(self.id, act));
        for i in 0..n {
            let topic = self.topic(act, i);
            if act == 3 && topic.kind == 4 && !self.secret() {
                continue;
            }
            if topic.kind == 3 && topic.arg == mask.fact {
                clarify = false
            }
            self.act(act, t, topic, NONE)?
        }
        if clarify {
            self.act(
                act,
                t,
                Topic {
                    kind: 3,
                    arg: mask.fact,
                },
                NONE,
            )?
        }
        Ok(())
    }
    pub(super) fn offer(&self, act: u32) -> Check {
        let to = if self.id < 8 {
            Topic {
                kind: 0,
                arg: self.id,
            }
        } else {
            Topic { kind: 7, arg: NONE }
        };
        for t in self.tones(act, 63) {
            match act {
                0 => self.act(act, t, to, NONE)?,
                7 | 8 => self.objects(act, t, to)?,
                16 | 17 | 19 => self.act(act, t, Topic { kind: 8, arg: NONE }, NONE)?,
                _ => self.about(act, t)?,
            }
        }
        Ok(())
    }
}
