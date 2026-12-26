use crate::{
    motivation::{interests, maximum, pressure},
    people::*,
    rules::NONE,
    scene::Scene,
};

struct Past {
    recent: bool,
    refused: bool,
    cue: u32,
    addressed: u32,
    owes: bool,
}
impl Past {
    #[inline(never)]
    fn inspect(s: Scene, id: u32) -> Self {
        let facts = s.book.facts;
        let mut p = Self {
            recent: false,
            refused: false,
            cue: NONE,
            addressed: 0,
            owes: false,
        };
        let mut addressed = NONE;
        for i in 0..facts.n {
            let (n, t) = (facts.at(i, 0), facts.at(i, 1));
            if n < s.turns.start || t == NONE {
                continue;
            }
            let (who, hit) = (facts.at(i, 2), s.directed(id, i));
            if t <= s.turns.tick && s.turns.tick - t <= 12 && s.direct(id, i) {
                p.cue = i
            }
            if t.saturating_add(12) > s.turns.tick && (id == who || hit) {
                p.recent = true
            }
            if hit && id != who && s.here(who) && facts.at(i, 3) == 4 {
                p.refused = true
            }
            addressed = if hit { n } else { NONE }
        }
        p.inspect_debts(s, id, addressed);
        p
    }

    fn inspect_debts(&mut self, s: Scene, id: u32, addressed: u32) {
        let debts = s.book.debts;
        if addressed != NONE {
            self.addressed = 4000
        }
        for i in 0..debts.n {
            if debts.at(i, 0) == id {
                self.owes = true;
                if addressed != NONE && debts.at(i, 2) == addressed {
                    self.addressed = 5000
                }
            }
        }
    }
    fn occasion(&self, s: Scene, a: Actor, perceived: u32) -> (i32, i32) {
        let i = self.cue;
        if i == NONE {
            return (0, 0);
        }
        let t = s.book.facts;
        let topic = t.at(i, 9);
        let open = t.at(i, 2) != a.id && t.at(i, 6) == 2 && t.at(i, 12) != 0 && topic != 4;
        let familiar = interests(s, a, topic, t.at(i, 10), perceived);
        (550 * open as i32, 350 * familiar as i32)
    }
}

#[derive(Default)]
struct Audience {
    risk: i32,
    rank: i32,
    fond: bool,
    seen: u32,
}
impl Audience {
    fn gather(s: Scene, a: Actor) -> Self {
        let mut v = Self::default();
        for id in s.ids().filter(|&j| j != a.id) {
            let view = s.now.aware(a.cell(), s.actor(id).cell());
            if !view.hears && !view.sees {
                continue;
            }
            v.seen |= 1 << id;
            let bond = a.get(a.link(id));
            v.fond |= view.hears && a.axis(id, 1) >= 6000;
            v.risk = v.risk.max(a.get(a.link(id) + VIEW));
            if bond > 0 && bond & 0xa000 != 0 {
                v.rank = v.rank.max((a.axis(id, 3) + a.axis(id, 5)) / 20);
            }
        }
        v
    }
}

fn leave(s: Scene, a: Actor, p: &Past) -> i32 {
    let directed = [5, 6, 7, 14].iter().any(|&k| a.get(WEIGHT + k) >= 7000);
    let goal = s.turns.goals & (1 << a.id) != 0 || (directed && p.refused);
    let wet = s.now.stage.wet && s.now.stage.g.cell(a.cell()) & 16 == 0;
    (a.greatest() - 5000).max(0)
        + (a.get(THREAT) - 6000).max(0)
        + (a.get(MOOD + 9) - 6000).max(0)
        + 1500 * matches!(s.now.phase, 0 | 4) as i32
        + 1000 * wet as i32
        + 3000 * goal as i32
}
fn stay(s: Scene, a: Actor, p: &Past) -> i32 {
    bp(a.get(NEED + 4), 3000)
        + bp(maximum(a, 6, s.live), 4000)
        + bp(a.get(NEED + 11), 2000)
        + 3000 * p.owes as i32
}
fn urge(s: Scene, a: Actor, p: &Past, social: i32) -> i32 {
    let friendly = a.effective(3) + 10000;
    let emotion = (0..10).map(|k| a.get(MOOD + k)).max().unwrap_or(0);
    let silence = s.turns.quiet.min(60) as i32 * 50;
    2000 + friendly * 3000 / 20000
        + p.addressed as i32
        + bp(emotion, 3000)
        + bp(social, 2000)
        + silence * friendly / 20000
        - (a.get(BODY) - 5000).max(0) / 2
}

#[inline(never)]
pub(super) fn compute(s: Scene, id: u32) {
    let (a, p) = (s.actor(id), Past::inspect(s, id));
    let v = Audience::gather(s, a);
    let (opening, known) = p.occasion(s, a, v.seen);
    let pause = 250 * (s.turns.quiet >= 4) as i32;
    let social = pressure(s, a);
    let voice = if s.turns.leaving & (1 << id) != 0 {
        i32::MIN
    } else {
        urge(s, a, &p, social) + opening + pause + known - v.risk / 12 - v.rank
    };
    let act = if p.recent { 13 } else { 18 };
    let tone = !(p.recent && v.fond) as i32;
    let data = [
        id as i32,
        leave(s, a, &p),
        stay(s, a, &p),
        act,
        tone,
        voice,
        social,
        opening,
        pause,
        known,
        -(v.risk / 12),
        -v.rank,
    ];
    for (k, x) in data.into_iter().enumerate() {
        s.put(320 + 12 * id + k as u32, x as u32)
    }
}
