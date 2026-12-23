//! Parallel private recollections of the same act, followed by one
//! ordered transaction to publish the fact and the changed relationships.
mod belief;
mod output;
mod past;
mod pledge;
mod report;

use crate::{
    rules::{Call, Check, Fault, List, NONE, Rule, require},
    scene::Scene,
    utterance::Label,
};

struct Note {
    s: Scene,
    id: u32,
    label: Label,
    band: u32,
    offenders: u32,
    believers: u32,
    view: [u32; 8],
    weights: List,
    key: u32,
    episode: u32,
}
fn audience(s: Scene, t: List, ceiling: u32) -> Check<[u32; 8]> {
    let mut v = [NONE; 8];
    for j in 0..t.n {
        let (id, p) = (t.at(j, 0), t.at(j, 1));
        require(s.here(id), Fault::Missing)?;
        require(p <= ceiling, Fault::Range)?;
        require(v[id as usize] == NONE, Fault::Duplicate)?;
        v[id as usize] = p;
    }
    Ok(v)
}
impl Note {
    fn read(c: &mut Call) -> Check<Self> {
        let s = Scene::frozen(c, 255)?;
        let id = c.range(0, 7)?;
        require(s.here(id), Fault::Missing)?;
        let label = Label::read(c)?;
        require(
            label.intensity <= 10000 && (label.blamed == NONE || label.blamed < 8),
            Fault::Range,
        )?;
        let band = c.next()?;
        let offenders = c.range(0, 255)?;
        let believers = c.next()?;
        require(band == NONE || band <= 4, Fault::Range)?;
        require(believers == NONE || believers < 256, Fault::Range)?;
        let mut view = audience(s, c.table(2)?, 2)?;
        require(view[id as usize] == NONE, Fault::Duplicate)?;
        view[id as usize] = 0;
        let weights = c.table(2)?;
        audience(s, weights, 10000)?;
        let key = Self::next_key(s)?;
        let episode = if (3..=5).contains(&label.topic.kind) {
            s.book.index(label.topic.arg)
        } else {
            NONE
        };
        Ok(Self {
            s,
            id,
            label,
            band,
            offenders,
            believers,
            view,
            weights,
            key,
            episode,
        })
    }

    fn next_key(s: Scene) -> Check<u32> {
        let f = s.book.facts;
        require(f.n < 512, Fault::Capacity)?;
        let mut key = s.turns.start;
        if f.n != 0 {
            key = key.max(f.at(f.n - 1, 0) + 1)
        }
        require(key != NONE, Fault::Time)?;
        Ok(key)
    }
    fn store<const N: usize>(&self, i: u32, vs: [u32; N]) {
        for (j, x) in vs.into_iter().enumerate() {
            self.s.put(i + j as u32, x)
        }
    }
    fn run(self, c: &mut Call) -> Check {
        let s = self.s;
        let r = c.team();
        let claim = self.message()?;
        if s.here(r.lane) {
            let res = self.remember(r.lane, claim);
            s.put(r.lane, res.err().map_or(0, |why| why as u32));
        }
        r.sync();
        let issue = s.ids().find_map(|id| Fault::decode(s.get(id)));
        r.sync();
        if let Some(e) = issue {
            return Err(e);
        }
        if s.here(r.lane) {
            self.deferred(r.lane)
        }
        r.sync();
        if r.lane != 0 {
            return Ok(());
        }
        let pledge = self.pledge()?;
        self.fact(c)?;
        pledge.trust(c, s)?;
        self.revealed(c)?;
        self.state(c, pledge)
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Remember => Note::read(c)?.run(c),
        Rule::Versions => belief::run(c),
        _ => Err(Fault::Unknown),
    }
}
