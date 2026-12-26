//! Per-listener spatial and social context is independent. Decisions
//! about fragments and misread tones share one ordered perception stream.
use crate::{
    acoustics::Voice,
    people::*,
    rules::{Call, Check, NONE},
    scene::{Scene, Theatre},
    streams::{Chance, Key},
    utterance::Label,
    verbs::TONES,
};

fn partner(s: Scene, a: u32) -> u32 {
    let f = s.book.facts;
    for i in (f.n.saturating_sub(12)..f.n).rev() {
        let time = f.at(i, 1);
        if time == NONE || f.at(i, 0) < s.turns.start || s.turns.tick.saturating_sub(time) > 24 {
            continue;
        }
        let targets = f.at(i, 8);
        if targets.count_ones() != 1 {
            continue;
        }
        let (sender, target) = (f.at(i, 2), targets.trailing_zeros());
        if sender == a && s.here(target) {
            return target;
        }
        if target == a && s.direct(a, i) && s.here(sender) {
            return sender;
        }
    }
    NONE
}
fn attention(a: Actor, author: u32, l: Label, p: u32) -> u32 {
    if l.targets == NONE || l.specified(a.id) {
        return 1;
    }
    if l.volume == 0 {
        return 6;
    }
    if l.volume == 2 {
        return 2;
    }
    if p == NONE {
        return 0;
    }
    if p == author {
        return 3;
    }
    if a.axis(author, 1) >= 6000 || a.axis(author, 5) >= 6000 {
        4
    } else {
        5
    }
}
fn chance(a: Actor, id: u32, l: Label, bands: i32, noise: i32) -> u32 {
    let ambiguity = TONES[l.tone as usize].0 as i32;
    let distrust = (-a.effective(1)).max(0);
    let bad = (a.axis(id, 6) - a.axis(id, 0)).max(0);
    let p = ambiguity + 500 * bands + noise / 5 - a.get(APT) / 4 + distrust / 4 + bad / 5
        - a.axis(id, 1) / 10;
    p.clamp(0, 9000) as u32
}
pub(super) fn prepare(s: Scene, author: u32, id: u32, l: Label) {
    let a = s.actor(id);
    let (from, to) = (s.actor(author).cell(), a.cell());
    let view = s.now.aware(from, to);
    let mut band = Voice::new(l.volume, s.now.noise as u32).earshot(s.now.stage.g, from, to);
    let (mut why, mut other) = (NONE, NONE);
    if !l.speech() {
        band = if l.specified(id) || view.sees { 0 } else { 2 }
    } else if band == 0 {
        let p = partner(s, id);
        let code = attention(a, author, l, p);
        if code >= 5 {
            band = 1
        }
        if code != 0 && (code != 1 || p != NONE) {
            why = code;
            other = p
        }
    }
    let p = chance(a, author, l, view.bands(), s.now.noise);
    for (j, x) in [band, view.sees as u32, why, other, p]
        .into_iter()
        .enumerate()
    {
        s.put(512 + 8 * id + j as u32, x)
    }
}

fn key(target: u32, purpose: u32) -> Key {
    Key {
        stream: 5,
        purpose,
        target,
    }
}
fn perspective(b: &mut Theatre, c: &mut Call, l: Label, id: u32) -> Check<u32> {
    let at = 512 + 8 * id;
    let band = b.state.get(at);
    if band == 0 {
        return Ok(0);
    }
    let p = if l.volume == 0 { 5000 } else { 3000 };
    if band == 1 && b.draw(c, key(id, 5), Chance::Test(p))? == 1 {
        return Ok(1);
    }
    if l.speech() && b.state.get(at + 1) == 1 {
        Ok(2)
    } else {
        Ok(NONE)
    }
}
fn mistake(b: &mut Theatre, c: &mut Call, author: u32, id: u32, tone: u32) -> Check<u32> {
    let a = b.state.actor(id);
    let worse = a.axis(author, 6) + (-a.effective(1)).max(0);
    let better = a.axis(author, 1) + a.axis(author, 4);
    let choices = TONES[tone as usize].1;
    let mut w = [0; 2];
    for (i, &(_, bad)) in choices.iter().enumerate() {
        w[i] = 10000 + if bad { worse } else { better } as u32;
    }
    let i = b.draw(c, key(id, 4), Chance::Weights(&w[..choices.len()]))?;
    Ok(choices[i as usize].0)
}
fn read(b: &mut Theatre, c: &mut Call, author: u32, id: u32, l: Label) -> Check {
    let at = 512 + 8 * id;
    if b.state.get(at + 5) != 0 {
        return Ok(());
    }
    let probability = b.state.get(at + 4);
    let wrong = b.draw(c, key(id, 3), Chance::Test(probability))? == 1;
    let tone = if wrong {
        mistake(b, c, author, id, l.tone)?
    } else {
        l.tone
    };
    b.state.put(at + 6, tone);
    b.state.put(at + 7, wrong as u32);
    Ok(())
}
pub(super) fn interpret(b: &mut Theatre, c: &mut Call, author: u32, l: Label) -> Check {
    let s = b.state;
    let first = c.reserve(34)?;
    let start = b.streams.seq;
    for id in s.ids().filter(|&i| i != author) {
        s.put(512 + 8 * id + 5, perspective(b, c, l, id)?);
    }
    for id in s.ids().filter(|&i| i != author) {
        read(b, c, author, id, l)?
    }
    b.streams.publish(c, first);
    c.fill(first + 33, b.streams.seq - start);
    Ok(())
}
pub(super) fn publish(c: &mut Call, s: Scene, author: u32) -> Check<u32> {
    let at = c.reserve(1)?;
    let (mut count, mut direct) = (0, 0);
    for id in s.ids().filter(|&i| i != author) {
        let offset = 512 + 8 * id;
        let value = |k| s.get(offset + k);
        let seen = value(5);
        if seen == NONE {
            continue;
        }
        if seen == 0 {
            direct |= 1 << id
        }
        let [reason, p] = if seen == 2 {
            [NONE; 2]
        } else {
            [value(2), value(3)]
        };
        let [tone, wrong, chance] = if seen == 0 {
            [value(6), value(7), value(4)]
        } else {
            [NONE, 0, NONE]
        };
        c.emit([id, seen, reason, p, tone, wrong, chance])?;
        count += 1
    }
    c.fill(at, count);
    Ok(direct)
}
