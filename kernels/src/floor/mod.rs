//! One lane per character inspects that character's own knowledge.
//! Ordered departures take priority over the shared weighted draw.
mod deposit;
mod input;
mod score;
mod window;
use crate::{
    rules::{Call, Check, Fault, NONE, Rule},
    scene::{Scene, Theatre},
    streams::{Chance, Key},
};

fn field(s: Scene, id: u32, k: u32) -> i32 {
    s.get(320 + 12 * id + k) as i32
}
use crate::scene::interruption;
type Pick = [u32; 4];
#[inline(never)]
fn departure(c: &mut Call, b: &mut Theatre) -> Check<Option<Pick>> {
    let s = b.state;
    let t = s.turns;
    for id in s.ids() {
        if (id == t.player && t.manual) || t.leaving & (1 << id) != 0 {
            continue;
        }
        if id != t.player && s.actor(id).greatest() >= 9000 {
            return Ok(Some([3, id, 0, 1]));
        }
        let lead = field(s, id, 1) - field(s, id, 2);
        if lead < 3000 {
            continue;
        }
        let key = Key {
            stream: 7,
            purpose: 9,
            target: id,
        };
        let p = (2 * lead).min(9500) as u32;
        if b.draw(c, key, Chance::Test(p))? != 0 {
            return Ok(Some([3, id, 0, 0]));
        }
    }
    Ok(None)
}
fn actor(c: &mut Call, b: &mut Theatre) -> Check<u32> {
    let s = b.state;
    if s.turns.asked != NONE {
        return Ok(s.turns.asked);
    }
    let (mut voters, mut weights, mut n) = ([0; 8], [0; 8], 0);
    for id in s.ids() {
        let score = field(s, id, 5);
        if score >= 4000 {
            voters[n] = id;
            weights[n] = score as u32;
            n += 1
        }
    }
    if n == 0 {
        return Ok(NONE);
    }
    let key = Key {
        stream: 2,
        purpose: 11,
        target: NONE,
    };
    Ok(voters[b.draw(c, key, Chance::Weights(&weights[..n]))? as usize])
}
fn pick(c: &mut Call, b: &mut Theatre, enabled: bool) -> Check<Pick> {
    if enabled && let Some(d) = departure(c, b)? {
        return Ok(d);
    }
    let id = actor(c, b)?;
    if id == NONE {
        return Ok([0, NONE, 0, 0]);
    }
    let t = b.state.turns;
    let manual = t.player == id && t.manual;
    Ok([1 + manual as u32, id, interruption(b.state, id) as u32, 0])
}
fn publish(s: Scene, c: &mut Call) -> Check {
    c.put(s.live.count_ones())?;
    for id in s.ids() {
        for j in 0..12 {
            c.put(field(s, id, j) as u32)?
        }
    }
    Ok(())
}
fn run(c: &mut Call) -> Check {
    let mut stage = Theatre::read(c)?;
    let enabled = c.range(0, 1)? == 1;
    let r = c.team();
    let s = stage.state;
    if s.here(r.lane) {
        score::compute(s, r.lane)
    }
    r.sync();
    if r.lane != 0 {
        return Ok(());
    }
    publish(s, c)?;
    let end = if s.live.count_ones() <= 1 {
        1
    } else {
        2 * (s.turns.quiet >= 60) as u32
    };
    let start = stage.streams.seq;
    let at = c.reserve(39)?;
    let result = pick(c, &mut stage, enabled)?;
    for (i, x) in result.into_iter().enumerate() {
        c.fill(at + i as u32, x)
    }
    c.fill(at + 4, end);
    stage.streams.publish(c, at + 5);
    c.fill(at + 38, stage.streams.seq - start);
    Ok(())
}
pub(crate) fn apply(rule: Rule, c: &mut Call) -> Check {
    match rule {
        Rule::Floor => run(c),
        Rule::Window => window::run(c),
        Rule::Minutes => deposit::run(c),
        Rule::Enter | Rule::Begin => input::enter(c, rule == Rule::Begin),
        _ => Err(Fault::Unknown),
    }
}
