use super::{
    Event,
    catalog::*,
    rows::View,
    scale::{Scale, Writer},
};
use crate::{changes::Changes, people::*};

impl Event {
    pub(super) fn actual(&self, a: Actor) -> i32 {
        let v = View::read(self, a, a.id, self.label.tone);
        let table = v.rows(self);
        if table.n == 0 {
            return 0;
        }
        Scale::adjust(self, &v, a, table.value).value
    }
    pub(super) fn writer<'a>(&self, d: &'a mut Changes, a: Actor) -> Writer<'a> {
        Writer {
            actor: a,
            deltas: d,
            to: self.author.id,
            witness: false,
        }
    }
    #[inline(never)]
    fn target(&self, d: &mut Changes, a: Actor) -> i32 {
        let v = View::read(self, a, a.id, self.tones[a.id as usize]);
        let mut w = self.writer(d, a);
        let value = w.apply(self, &v);
        let id = self.author.id;
        if (value >= 2 && a.axis(id, 6) >= 6000) || (value <= -2 && a.axis(id, 1) >= 6000) {
            w.plain(self, &[(EM_SURPRISE, 2)])
        }
        d.add(a, id, PV_PERCEIVED_HOSTILITY, 1000 * (-value).max(0));
        d.add(a, id, PV_PERCEIVED_INTEREST, 500 * value.max(0));
        d.add(
            a,
            id,
            PV_PERCEIVED_THREAT,
            2000 * (self.label.act == 10) as i32,
        );
        value
    }
    #[inline(never)]
    fn witness(&self, d: &mut Changes, a: Actor) -> i32 {
        let subject = if self.targets == 0 {
            self.author.id
        } else {
            self.targets.trailing_zeros()
        };
        let v = View::read(self, a, subject, self.tones[a.id as usize]);
        let mut w = self.writer(d, a);
        w.witness = true;
        let value = if self.targets == 0 {
            0
        } else {
            w.apply(self, &v)
        };
        w.witness = false;
        if v.new_fact {
            w.plain(self, &[(DR_CURIOSITY, -1)])
        }
        if value <= -2 {
            for id in self.ids(self.targets) {
                if a.axis(id, 1) >= 6000 {
                    w.to = id;
                    w.plain(self, &[(EM_ANGER, 1), (DR_CARE, 2)])
                }
            }
        }
        let exposed = self.exposed(self.reference());
        for id in 0..8 {
            if exposed & (1 << id) != 0 && a.directed(id, 3) > 0 {
                w.to = id;
                w.plain(self, &[(DR_JUSTICE, -3)])
            }
        }
        let hostility = if value <= -2 { -500 * value } else { 0 };
        d.add(a, self.author.id, PV_PERCEIVED_HOSTILITY, hostility);
        value
    }
    fn jealousy(&self, d: &mut Changes, a: Actor) {
        if !matches!(self.label.tone, 0 | 3) {
            return;
        }
        let mut w = self.writer(d, a);
        for id in self.ids(self.targets) {
            let labels = a.get(a.link(id));
            let jealous = a.axis(id, 4) >= 6000 || labels >= 0 && labels & 160 != 0;
            if a.id != id && self.real(id) >= 1 && jealous {
                w.plain(self, &[(EM_JEALOUSY, 2), (AX_RESENTMENT, 1)])
            }
        }
    }
    pub(super) fn interpretations(&self, d: &mut Changes) {
        for id in self.ids(self.targets) {
            let v = self.target(d, self.s.actor(id));
            self.s.put(520 + id, v as u32)
        }
        for id in self.ids(self.direct & !self.targets) {
            let v = self.witness(d, self.s.actor(id));
            self.s.put(520 + id, v as u32)
        }
        for id in self.ids(self.direct | self.seen) {
            self.jealousy(d, self.s.actor(id))
        }
    }
    pub(super) fn relief(&self, d: &mut Changes) {
        for id in self.ids(self.direct) {
            let target = self.targets & (1 << id) != 0;
            let a = self.s.actor(id);
            if !target && !self.interested(a) {
                continue;
            }
            let amount = if target && self.s.get(520 + id) as i32 >= 1 {
                2000
            } else {
                1000
            };
            d.add(a, self.author.id, EM_BOREDOM, -a.get(MOOD + 9).min(amount))
        }
    }
}
