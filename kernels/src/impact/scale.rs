use super::{Event, catalog::*, rows::View};
use crate::{
    changes::Changes,
    people::{Actor, bp},
    rules::NONE,
};

#[derive(Clone, Copy)]
pub(super) struct Scale {
    unit: i32,
    positive: i32,
    negative: i32,
    extras: &'static [Term],
    pub value: i32,
}
impl Scale {
    pub fn plain(unit: i32) -> Self {
        Self {
            unit,
            positive: 10000,
            negative: 10000,
            extras: &[],
            value: 0,
        }
    }
    pub fn adjust(e: &Event, view: &View, a: Actor, value: i32) -> Self {
        let mut m = Self::plain(e.unit);
        m.value = value;
        let tone = if e.label.act == 19 { 1 } else { view.tone };
        match tone {
            0 => m.positive = 12000,
            2 if view.fond >= 5000 => {
                m.negative = 5000;
                m.value += (value < 0) as i32
            }
            3 => m.attraction(view, a),
            4 => m.ironize(),
            5 => {
                m.positive = 0;
                m.negative = 15000;
                m.value = value.min(0) - 2;
                m.extras = &[(EM_FEAR, 1), (EM_ANGER, 1)]
            }
            _ => (),
        }
        m.value = m.value.clamp(-3, 3);
        m
    }
    fn attraction(&mut self, v: &View, a: Actor) {
        if v.attraction >= 5000 {
            self.value += 1;
            self.extras = &[(AX_ATTRACTION, 1), (DR_DESIRE, -1)]
        } else if a.effective(9) < 0 {
            self.value -= 1;
            self.positive = 0;
            self.extras = &[(EM_SHAME, 2), (EM_DISGUST, 1), (DR_DIGNITY, 1)]
        } else {
            self.positive = 5000
        }
    }
    fn ironize(&mut self) {
        self.positive = 2500;
        self.extras = if self.value >= 1 {
            &[
                (AX_RESENTMENT, 1),
                (AX_RESPECT, -1),
                (EM_ANGER, 1),
                (EM_SHAME, 1),
            ]
        } else {
            &[(AX_RESENTMENT, 1), (AX_RESPECT, -1)]
        };
        self.value = self.value.min(0) - 1;
    }
    fn amount(self, k: u32, times: i32) -> i32 {
        let base = if (10..18).contains(&k) {
            self.unit / 2
        } else {
            self.unit
        };
        let amount = base * times;
        let good = match k {
            EM_SURPRISE | AX_DEPENDENCE => return amount,
            EM_JOY | AX_TRUST | AX_AFFECTION | AX_RESPECT | AX_ATTRACTION | AX_CLOSENESS => 1,
            _ => -1,
        };
        bp(
            amount,
            if amount.signum() == good {
                self.positive
            } else {
                self.negative
            },
        )
    }
}
fn emotion(a: Actor, to: u32, code: u32, base: i32) -> i32 {
    let bonus = match code {
        EM_FEAR | AMPLIFIED_FEAR => -a.effective(0) / 2,
        EM_ANGER => a.effective(2) / 2,
        EM_GUILT => a.effective(7) / 2,
        _ => 0,
    };
    let gained = bp(base.max(0), 10000 + bonus) + base.min(0);
    if code == AMPLIFIED_FEAR {
        bp(gained, 10000 + a.axis(to, 5))
    } else {
        gained
    }
}

pub(super) struct Writer<'a> {
    pub deltas: &'a mut Changes,
    pub actor: Actor,
    pub to: u32,
    pub witness: bool,
}
impl Writer<'_> {
    #[inline(never)]
    pub fn terms(&mut self, e: &Event, terms: &[Term], scale: Scale) {
        for &(key, times) in terms {
            let mut code = e.answer.resolve(key);
            if code == NONE {
                continue;
            }
            let mut delta = scale.amount(code, times);
            if code < 10 || code == AMPLIFIED_FEAR {
                delta = emotion(self.actor, self.to, code, delta);
                if code == AMPLIFIED_FEAR {
                    code = EM_FEAR
                }
            } else if self.witness {
                continue;
            }
            self.deltas.add(
                self.actor,
                self.to,
                code,
                if self.witness { delta / 2 } else { delta },
            );
        }
    }
    pub fn plain(&mut self, e: &Event, terms: &[Term]) {
        self.terms(e, terms, Scale::plain(e.unit))
    }
    pub fn apply(&mut self, e: &Event, v: &View) -> i32 {
        let table = v.rows(e);
        if table.n == 0 {
            return 0;
        }
        let scale = Scale::adjust(e, v, self.actor, table.value);
        for r in &table.rows[..table.n] {
            self.terms(e, r.1, scale)
        }
        self.plain(e, scale.extras);
        scale.value
    }
}
