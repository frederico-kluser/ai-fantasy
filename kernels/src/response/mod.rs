//! Request bands and the separate lie-inspection API. Appraisal uses
//! reported accounts and evidence, not an additional detection draw.
mod doubt;
use crate::{
    persuasion::{Bands, fixed, prepare_debts, widths},
    rules::{Call, Check, Fault, Rule},
    scene::Theatre,
};

fn inspect(c: &mut Call, mut b: Theatre) -> Check {
    let id = c.range(0, 7)?;
    let manual = c.range(0, 1)? == 1;
    let trial = c.range(0, 9999)?;
    let s = b.state;
    prepare_debts(s);
    if c.team().lane != 0 {
        return Ok(());
    }
    let start = b.streams.seq;
    let at = c.reserve(34)?;
    let bands = Bands::draw(&mut b, c, id, manual)?;
    b.streams.publish(c, at);
    c.fill(at + 33, b.streams.seq - start);
    let head = c.reserve(1)?;
    let mut n = 0;
    for j in 0..s.book.debts.n {
        let p = s.get(512 + j * 2);
        if p == 0 {
            continue;
        }
        c.emit([j, s.get(513 + j * 2), p])?;
        c.emit(widths(p))?;
        c.put(band_at(p, trial))?;
        n += 1
    }
    c.fill(head, n);
    c.put(bands.n)?;
    for i in 0..bands.n {
        let entry = bands.at(i);
        c.emit(entry)?;
        c.emit(fixed(entry[2]))?
    }
    Ok(())
}
fn band_at(p: u32, trial: u32) -> u32 {
    let mut edge = 0;
    for (j, w) in widths(p).into_iter().enumerate() {
        edge += w;
        if trial < edge {
            return j as u32;
        }
    }
    4
}
pub(crate) fn apply(rule: Rule, c: &mut Call) -> Check {
    let b = Theatre::read(c)?;
    match rule {
        Rule::Reply => inspect(c, b),
        Rule::Deception => {
            if c.team().lane == 0 {
                doubt::run(c, b)
            } else {
                Ok(())
            }
        }
        _ => Err(Fault::Unknown),
    }
}
