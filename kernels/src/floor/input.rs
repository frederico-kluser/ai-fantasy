//! Apply control before deciding. An outstanding manual turn reuses
//! its prior draw. Forcing prepends a selector, even when it is impossible.
use super::{field, interruption, pick, score};
use crate::{
    rules::{Call, Check, Fault, NONE, require},
    scene::{Scene, Theatre},
};

fn read_player(c: &mut Call, b: &mut Theatre, kind: u32) -> Check {
    let id = c.next()?;
    require(
        id == b.state.turns.player && b.state.here(id),
        Fault::Denied,
    )?;
    let t = &mut b.state.turns;
    if kind == 1 {
        t.manual = c.range(0, 1)? != 0
    } else if t.waiting == 0 {
        t.asked = id
    }
    Ok(())
}
fn apply(c: &mut Call, b: &mut Theatre) -> Check<Option<[u32; 11]>> {
    let kind = c.range(0, 5)?;
    let t = b.state.turns;
    require(t.ended == 0, Fault::Time)?;
    match kind {
        1 | 2 => read_player(c, b, kind)?,
        3 => b.options.likely = c.range(0, 1)? != 0,
        4 => b.options.front = Some([c.range(0, 1)?, c.next()?, c.next()?, c.next()?]),
        5 => {
            require(t.waiting != 0, Fault::Conflict)?;
            let mut label = [0; 11];
            for word in &mut label {
                *word = c.next()?
            }
            return Ok(Some(label));
        }
        _ => (),
    }
    Ok(None)
}
fn controls(c: &mut Call, b: &Theatre) -> Check {
    let opts = &b.options;
    c.emit([
        b.state.turns.manual as u32,
        opts.likely as u32,
        opts.entries.n + opts.front.is_some() as u32,
    ])?;
    if let Some(x) = opts.front {
        c.emit(x)?
    }
    for i in 0..opts.entries.n {
        c.emit(opts.entries.selector(i))?
    }
    Ok(())
}
fn leave(s: Scene, id: u32) -> [u32; 11] {
    let (act, tone) = (field(s, id, 3) as u32, field(s, id, 4) as u32);
    let (targets, topic) = if act == 13 { (NONE, 7) } else { (0, 8) };
    [
        act, tone, targets, topic, NONE, 3000, 1, 0, NONE, NONE, NONE,
    ]
}

fn route(c: &mut Call, b: &mut Theatre, manual: bool) -> Check<[u32; 3]> {
    let t = b.state.turns;
    if t.waiting != 0 {
        require(b.state.here(t.player), Fault::Missing)?;
        let kind = if manual {
            3
        } else if t.manual {
            0
        } else {
            4
        };
        return Ok([kind, t.player, t.waiting - 1]);
    }
    let [kind, id, blocked, _] = pick(c, b, true)?;
    Ok(match kind {
        0 => [1, NONE, 0],
        1 => [4, id, blocked],
        2 => [0, id, blocked],
        _ => [2, id, interruption(b.state, id) as u32],
    })
}
pub(super) fn enter(c: &mut Call) -> Check {
    let mut b = Theatre::read(c)?;
    let manual = apply(c, &mut b)?;
    let r = c.team();
    let s = b.state;
    if s.turns.waiting == 0 && s.here(r.lane) {
        score::compute(s, r.lane)
    }
    r.sync();
    if r.lane != 0 {
        return Ok(());
    }
    let head = c.reserve(3)?;
    controls(c, &b)?;
    let seq = b.streams.seq;
    let count = c.reserve(1)?;
    let result = route(c, &mut b, manual.is_some())?;
    for (i, v) in result.into_iter().enumerate() {
        c.fill(head + i as u32, v)
    }
    c.fill(count, b.streams.seq - seq);
    if let Some(data) = manual {
        c.emit(data)?
    }
    if result[0] == 2 {
        c.emit(leave(s, result[1]))?
    }
    Ok(())
}
