use crate::{
    people::*,
    rules::{Call, Check, Fault, NONE, require},
    scene::Theatre,
    streams::{Chance, Key},
    utterance::Label,
    utterance::sincerity,
};

fn claimed(l: Label, answered: u32) -> u32 {
    let refers = l.lie && (3..=5).contains(&l.topic.kind);
    if refers && (l.act == 3 || l.act == 12 && answered == 6) {
        l.topic.arg
    } else {
        NONE
    }
}
use crate::utterance::answer;
fn settle(c: &mut Call, b: &mut Theatre, by: Actor, id: u32, m: u32) -> Check<u32> {
    let s = b.state;
    let a = s.actor(id);
    if !s.details(m) {
        let p = ((a.axis(by.id, 0) + sincerity(a, by.id)) / 2).clamp(500, 9500);
        let key = Key {
            stream: 6,
            purpose: 6,
            target: id,
        };
        return Ok(3 - b.draw(c, key, Chance::Test(p as u32))?);
    }
    let table = s.book.copies;
    if table.at(m, 6) != NONE || table.at(m, 3) < 5000 {
        return Ok(1);
    }
    let p = 4000 + a.get(APT) / 2 - by.get(APT + 1) / 4;
    let key = Key {
        stream: 5,
        purpose: 7,
        target: id,
    };
    Ok(1 - b.draw(c, key, Chance::Test(p as u32))?)
}
fn shift(kind: u32) -> [i32; 4] {
    match kind {
        0 => [-1500, 1000, -3000, 2000],
        3 => [0, 0, -1500, 0],
        _ => [0; 4],
    }
}
pub(super) fn run(c: &mut Call, mut b: Theatre) -> Check {
    let s = b.state;
    let author = c.range(0, 7)?;
    let l = Label::read(c)?;
    let (answered, fact) = (c.next()?, c.next()?);
    let (heard, prior, signals) = (c.next()?, c.next()?, c.next()?);
    require(s.here(author) && heard & !s.live == 0, Fault::Missing)?;
    c.emit([claimed(l, answered), answer(l), signals & heard & !prior])?;
    let start = b.streams.seq;
    let at = c.reserve(34)?;
    let i = s.book.index(fact);
    for id in s.ids().filter(|&id| heard & (1 << id) != 0) {
        let m = if i == NONE { NONE } else { s.known(id, i) };
        s.put(512 + id, settle(c, &mut b, s.actor(author), id, m)?);
        let importance = if m == NONE {
            NONE
        } else {
            s.book.copies.at(m, 5).saturating_add(3000).min(10000)
        };
        s.put(520 + id, importance)
    }
    b.streams.publish(c, at);
    c.fill(at + 33, b.streams.seq - start);
    c.put(heard.count_ones())?;
    for id in s.ids().filter(|&id| heard & (1 << id) != 0) {
        let kind = s.get(512 + id);
        c.emit([id, kind, s.get(520 + id)])?;
        c.emit(shift(kind).map(|x| x as u32))?
    }
    Ok(())
}
