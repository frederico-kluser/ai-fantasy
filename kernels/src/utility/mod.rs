//! Each candidate is scored independently, including all intermediate
//! reasons. The small personal history is shared read-only after preparation.
mod drives;
mod report;
mod social;
mod ties;

use crate::{
    alternative::Alternative,
    people::{Actor, bp},
    preference::Style,
    rules::{Call, Check, Fault, List, NONE, Rule, require},
    scene::Scene,
    utterance::Label,
};
const WEIGHTS: u32 = 9600;
const RECENT: u32 = 9632;
const ROOT: u32 = 9800;
const ERROR: u32 = 11000;
const FIELDS: u32 = 20;

struct Context {
    s: Scene,
    a: Actor,
    hear: u32,
    repair: [u32; 5],
    witness: [u32; 11],
    candidates: List,
    body: i32,
}
struct Grade<'a> {
    ctx: &'a Context,
    l: Label,
    answers: bool,
    to: u32,
    listeners: u32,
}

fn next<const N: usize>(c: &mut Call) -> Check<[u32; N]> {
    let mut fields = [0; N];
    for v in &mut fields {
        *v = c.next()?
    }
    Ok(fields)
}
impl Context {
    fn read(c: &mut Call) -> Check<Self> {
        let s = Scene::frozen(c, 255)?;
        let id = c.range(0, 7)?;
        require(s.here(id), Fault::Missing)?;
        let a = s.actor(id);
        let [hear, ..] = next::<8>(c)?;
        let repair = next(c)?;
        let witness = next(c)?;
        require(hear & !(s.live & !(1 << id)) == 0, Fault::Conflict)?;
        require(
            repair[0] == NONE || (repair[1] < 8 && repair[4] <= 4),
            Fault::Range,
        )?;
        require(
            witness[0] == NONE
                || witness[1] < 8
                    && witness[2] < 8
                    && witness[9] < 256
                    && witness[10] <= 1
                    && (witness[8] as i32).unsigned_abs() <= 1000,
            Fault::Range,
        )?;
        let candidates = c.table(12)?;
        require(candidates.n <= 1536, Fault::Capacity)?;
        let body = a.greatest();
        Ok(Self {
            s,
            a,
            hear,
            repair,
            witness,
            candidates,
            body,
        })
    }
    fn prepare(&self, c: &mut Call) -> Check {
        let s = self.s;
        let r = c.team();
        if r.lane == 0 {
            for (i, w) in crate::motivation::weights(self.a).into_iter().enumerate() {
                s.put(WEIGHTS + i as u32, w as u32)
            }
            self.recent();
        }
        let mut i = r.lane;
        while i < s.book.facts.n {
            s.put(ROOT + i, self.origin(i));
            i += r.width
        }
        if s.here(r.lane) && r.lane != self.a.id {
            self.history(r.lane)
        }
        r.sync();
        let mut n = 1;
        for id in s.ids().filter(|&id| id != self.a.id) {
            n += 5 + s.get(ties::slot(id) + 4)
        }
        let at = c.reserve(n)?;
        if r.lane == 0 {
            self.describe(c, at)
        }
        Ok(())
    }
    fn grade(&self, q: Alternative) -> Grade<'_> {
        let target = q.l.targets;
        let listeners = if target == NONE { self.hear } else { target };
        let to = if target.count_ones() == 1 {
            target.trailing_zeros()
        } else {
            NONE
        };
        Grade {
            ctx: self,
            l: q.l,
            answers: q.answers,
            to,
            listeners,
        }
    }
    fn run(&self, c: &mut Call) -> Check {
        self.prepare(c)?;
        let n = self.candidates.n;
        let pos = c.reserve(1 + FIELDS * n)?;
        let r = c.team();
        if r.lane == 0 {
            c.fill(pos, n)
        }
        let mut index = r.lane;
        let mut issue = 0;
        while index < n {
            match Alternative::read(self.candidates, index) {
                Ok(q) => self.grade(q).write(c, pos + 1 + FIELDS * index),
                Err(e) => {
                    issue = (index + 1) * 16 + e as u32;
                    break;
                }
            }
            index += r.width
        }
        self.s
            .put(ERROR + r.lane, if issue == 0 { NONE } else { issue });
        r.sync();
        let bad = (0..r.width)
            .map(|j| self.s.get(ERROR + j))
            .min()
            .unwrap_or(NONE);
        if let Some(e) = Fault::decode(bad % 16) {
            return Err(e);
        }
        Ok(())
    }
}
impl Grade<'_> {
    #[inline(never)]
    fn write(&self, c: &Call, at: u32) {
        let q = self.ctx;
        let style = Style {
            act: self.l.act,
            tone: self.l.tone,
        };
        let mut traits = style.traits(q.a);
        if self.l.lie {
            traits += bp(q.a.effective(7), -3000)
        }
        let (episode, reaction) = self.cue();
        let [root, total, informed, echo] = self.progress();
        let body = (q.body >= 5000) as u32 + (q.body >= 7500) as u32 + (q.body >= 9000) as u32;
        let terms = [
            self.drives(),
            style.emotion(q.a).0,
            traits,
            style.audience(q.a, self.listeners & q.s.live & !(1 << q.a.id)),
            self.association(),
            self.repeat(),
            4000 * self.answers as i32,
            self.repair(),
            self.physical(),
            reaction,
            echo as i32,
            self.commitment(),
            self.directed(),
            self.mediate(),
        ];
        let sum = terms.iter().sum::<i32>();
        c.fill(at, sum as u32);
        for (i, t) in terms.into_iter().enumerate() {
            c.fill(at + i as u32 + 1, t as u32)
        }
        for (i, x) in [body, episode, root, total, informed]
            .into_iter()
            .enumerate()
        {
            c.fill(at + i as u32 + 15, x)
        }
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(code == Rule::Utility, Fault::Unknown)?;
    Context::read(c)?.run(c)
}
