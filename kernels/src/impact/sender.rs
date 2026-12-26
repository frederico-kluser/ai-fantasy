use super::{
    Event,
    catalog::*,
    scale::{Scale, Writer},
};
use crate::{changes::Changes, people::*, rules::NONE, scene::interruption};

impl Event {
    fn responder(&self, w: &mut Writer<'_>) {
        let b = self.answer;
        w.to = b.creditor;
        if b.band <= 2 {
            match b.act {
                7 => {
                    w.plain(self, &[(GIVER, -1)]);
                    if b.material() {
                        w.plain(self, &[(DR_MATERIAL_SECURITY, 1)])
                    }
                }
                8 => w.plain(self, &[(RECEIVER, -3)]),
                9 => w.plain(
                    self,
                    &[(DR_JUSTICE, -2), (AX_RESENTMENT, -2), (AX_CLOSENESS, 1)],
                ),
                10 => w.plain(self, &[(EM_FEAR, 1), (AX_RESENTMENT, 2), (DR_DIGNITY, 2)]),
                _ => (),
            }
        } else if b.act == 10 && matches!(b.band, 3 | 4) {
            w.plain(self, &[(DR_DIGNITY, -1)])
        }
    }
    pub(super) fn reaction(&self, d: &mut Changes) {
        let a = self.author;
        let mut w = self.writer(d, a);
        if self.label.lie && a.effective(7) > 0 {
            w.plain(self, &[(EM_GUILT, 1)])
        }
        for id in self.ids(self.targets) {
            if self.real(id) > -2 {
                continue;
            }
            w.to = id;
            if a.axis(id, 1) >= 6000 {
                w.plain(self, &[(EM_GUILT, 1)])
            }
            if a.directed(id, 3) >= 5000 {
                w.plain(self, &[(DR_JUSTICE, -2)]);
                if a.effective(2) > 0 {
                    w.plain(self, &[(EM_JOY, 1)])
                }
            }
        }
        if self.answer.index != NONE {
            self.responder(&mut w)
        }
    }
    fn warned(&self, a: Actor) -> bool {
        let t = self.label.topic;
        self.label.act == 3 && t.kind == 0 && t.arg < 8 && a.get(a.link(t.arg) + VIEW) >= 6000
    }
    pub(super) fn interrupt(&self, d: &mut Changes) {
        let s = self.s;
        if !interruption(s, self.author.id) {
            return;
        }
        let (debts, f) = (s.book.debts, s.book.facts);
        let Some(i) = (0..f.n).rev().find(|&i| f.at(i, 1) != NONE) else {
            return;
        };
        for j in 0..debts.n {
            let id = debts.at(j, 0);
            if id >= 8 || self.direct & (1 << id) == 0 || debts.at(j, 2) != f.at(i, 0) {
                continue;
            }
            let a = s.actor(id);
            let mut w = self.writer(d, a);
            if self.warned(a) {
                w.plain(self, &[(DR_RECOGNITION, 1)])
            } else {
                w.plain(
                    self,
                    &[(EM_ANGER, 1), (DR_RECOGNITION, 1), (AX_RESPECT, -1)],
                )
            }
        }
    }
    pub(super) fn ignored(&self, d: &mut Changes) {
        if self.answer.index != NONE {
            return;
        }
        let t = self.s.book.debts;
        for j in 0..t.n {
            let id = t.at(j, 1);
            if self.s.here(id) && t.at(j, 0) == self.author.id {
                self.writer(d, self.s.actor(id))
                    .terms(self, IGNORED.1, Scale::plain(400))
            }
        }
    }
}
