//! Legality diagnostics are independent from observational projections.
//! A projection can be requested even for a counterfactual act.
mod listen;
mod validate;
use crate::{
    rules::{Call, Check, Fault, NONE, Rule, require},
    scene::{Scene, Theatre, interruption},
    utterance::Label,
};

fn create(c: &mut Call, s: Scene, id: u32, l: Label, direct: u32) -> Check {
    let f = s.book.facts;
    let n = if l.binds() { l.targets & direct } else { 0 };
    c.put(n.count_ones())?;
    let last = if f.n == 0 { 0 } else { f.at(f.n - 1, 0) + 1 };
    let key = last.max(s.turns.start);
    require(key != NONE, Fault::Capacity)?;
    for who in s.ids().filter(|&i| n & (1 << i) != 0) {
        c.emit([
            who,
            id,
            key,
            l.act,
            l.topic.kind,
            l.topic.arg,
            s.turns.tick,
            i32::MIN as u32,
        ])?
    }
    Ok(())
}

fn changes(c: &mut Call, s: Scene, by: u32, reply: u32) -> Check {
    let d = s.book.debts;
    let ends = |i| {
        if by == NONE {
            s.turns.tick.saturating_sub(d.at(i, 6)) >= 12
        } else if reply == NONE {
            d.at(i, 0) == by
        } else {
            i == reply
        }
    };
    let start = c.reserve(1)?;
    let mut count = 0;
    for i in 0..d.n {
        if !ends(i) {
            c.put(i)?;
            count += 1
        }
    }
    c.fill(start, count);
    c.put(d.n - count)?;
    for i in 0..d.n {
        if ends(i) {
            c.emit([i, (reply == NONE) as u32])?
        }
    }
    Ok(())
}

fn hear(c: &mut Call, mut b: Theatre, id: u32, l: Label) -> Check {
    let r = c.team();
    let s = b.state;
    if s.here(r.lane) && id != r.lane {
        listen::prepare(s, id, r.lane, l)
    }
    r.sync();
    if r.lane != 0 {
        return Ok(());
    }
    listen::interpret(&mut b, c, id, l)?;
    let reply = l.answered(s, id);
    c.emit([l.duration(), interruption(s, id) as u32, reply])?;
    let direct = listen::publish(c, s, id)?;
    create(c, s, id, l, direct)?;
    changes(c, s, id, reply)?;
    changes(c, s, NONE, NONE)
}

pub(crate) fn apply(rule: Rule, c: &mut Call) -> Check {
    let b = Theatre::read(c)?;
    let id = c.range(0, 7)?;
    require(b.state.here(id), Fault::Missing)?;
    let l = Label::read(c)?;
    match rule {
        Rule::Legality => {
            if c.team().lane == 0 {
                validate::check(c, b.state, id, l)
            } else {
                Ok(())
            }
        }
        Rule::Hearing => hear(c, b, id, l),
        _ => Err(Fault::Unknown),
    }
}
