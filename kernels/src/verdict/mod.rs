//! Stable top five, exact label identity and one choice draw per author.
//! The same lane owns a candidate in all rounds. Scores and answer flags
//! are deliberately outside the eleven words used for deduplication.
mod rank;

use crate::{
    rules::{Call, Check, Fault, List, NONE, Rule, require},
    scene::{Scene, Theatre},
    streams::{Chance, Key},
};
const K: usize = 5;
struct Election {
    s: Scene,
    list: List,
}
struct Finalists {
    order: [u32; K],
    n: usize,
    total: u32,
    hostile: u32,
}

fn weight(v: i32, low: i32, control: i32) -> u32 {
    let lead = (i64::from(v) - i64::from(low) + 1).min(10000) as u32;
    if control >= 3000 {
        lead * lead
    } else if control <= -3000 {
        lead + 2000
    } else {
        lead
    }
}
impl Election {
    fn score(&self, i: u32) -> i32 {
        self.list.at(i, 12) as i32
    }
    fn publish(&self, c: &mut Call, stage: &mut Theatre, id: u32, top: &Finalists) -> Check {
        require(top.n != 0, Fault::Invalid)?;
        let control = self.s.actor(id).effective(4);
        let low = self.score(top.order[top.n - 1]);
        let mut weights = [0; K];
        for (j, x) in weights.iter_mut().take(top.n).enumerate() {
            *x = weight(self.score(top.order[j]), low, control);
        }
        let key = Key {
            stream: 3,
            purpose: 10,
            target: id,
        };
        let at = c.reserve(34)?;
        let k = stage.draw(c, key, Chance::Weights(&weights[..top.n]))?;
        stage.streams.publish(c, at);
        c.fill(at + 33, 1);
        c.emit([top.order[k as usize], top.total, top.hostile, top.n as u32])?;
        for (j, w) in weights.into_iter().take(top.n).enumerate() {
            let i = top.order[j];
            c.emit([i, self.score(i) as u32, w])?
        }
        Ok(())
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(code == Rule::Verdict, Fault::Unknown)?;
    let mut stage = Theatre::read(c)?;
    let id = c.range(0, 7)?;
    require(stage.state.here(id), Fault::Missing)?;
    let list = c.table(13)?;
    require(list.n != 0, Fault::Invalid)?;
    require(list.n <= 1536, Fault::Capacity)?;
    let round = Election {
        s: stage.state,
        list,
    };
    let top = round.rank()?;
    if c.team().lane != 0 {
        return Ok(());
    }
    round.publish(c, &mut stage, id, &top)
}
