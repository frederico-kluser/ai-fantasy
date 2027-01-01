//! FUT-15. Detach one authorized view. Accept only an exact echo and a
//! catalog choice in a separate presentation log.
use crate::{Check, Fault, Page, require};

const NONE: u32 = u32::MAX;
const KEY: u32 = 13;
const PACKET: u32 = 32;
const RECORD: u32 = PACKET + 2;
const LOG: u32 = 70;
const FIRST: u32 = 1;
const SECOND: u32 = 2;
const READY: u32 = 0;
const MURMUR: u32 = 3;

fn header(p: &Page) -> Check {
    require(
        p.get(1) == 1 && p.get(6) != NONE && p.get(7) != NONE,
        Fault::Invalid,
    )?;
    require(
        p.get(8) > 0 && p.get(11) <= 1 && p.get(12) <= 1,
        Fault::Range,
    )?;
    let role = p.get(9);
    require(
        role <= 1 && (role == 0) == (p.get(10) == NONE),
        Fault::Denied,
    )
}

fn copy(p: &mut Page, start: u32, n: u32) -> Check {
    for i in 0..n {
        p.put(p.get(start + i))?;
    }
    Ok(())
}

fn blank(p: &Page, start: u32, end: u32) -> Check {
    for i in start..end {
        require(p.get(i) == NONE, Fault::Denied)?;
    }
    Ok(())
}

fn audience(p: &Page) -> Check {
    let (speaker, target) = (p.get(26), p.get(27));
    let (author, mask) = (p.get(17), p.get(18));
    require(author < 8 && speaker != NONE, Fault::Invalid)?;
    if target == NONE {
        return require(mask == NONE, Fault::Invalid);
    }
    require(speaker != target && mask > 0 && mask <= 128, Fault::Invalid)?;
    let mut bit = 1;
    while bit < mask {
        bit *= 2;
    }
    require(bit == mask && mask & (1 << author) == 0, Fault::Invalid)
}

fn commercial(p: &Page, act: u32) -> Check {
    require(matches!(act, 2 | 7 | 8 | 11 | 12), Fault::Invalid)?;
    require(
        p.get(27) != NONE && p.get(28) == NONE && p.get(22) != NONE,
        Fault::Invalid,
    )?;
    let object = if act == 7 || act == 8 { 3 } else { NONE };
    require(p.get(25) == object, Fault::Invalid)?;
    for i in 29..33 {
        require(p.get(i) > 0, Fault::Range)?;
    }
    Ok(())
}

fn voice(p: &Page) -> Check {
    require(p.get(14) == 1 && p.get(16) == p.get(6), Fault::Conflict)?;
    require(
        p.get(20) < 6 && p.get(23) <= 10000 && p.get(24) <= 2,
        Fault::Range,
    )?;
    audience(p)?;
    let act = p.get(19);
    if p.get(21) == 1 {
        return commercial(p, act);
    }
    require(
        p.get(21) == 0 && p.get(22) < 8 && p.get(28) != NONE,
        Fault::Invalid,
    )?;
    require(matches!(act, 2 | 3) && p.get(25) == NONE, Fault::Invalid)?;
    blank(p, 29, 33)
}

fn witness(p: &mut Page) -> Check {
    let kind = p.get(33);
    if kind == 0 {
        return Ok(());
    }
    require(kind == 2 || kind == 3, Fault::Invalid)?;
    require(p.get(35) == p.get(6), Fault::Conflict)?;
    let tone = p.get(36);
    require(
        if kind == 2 { tone < 6 } else { tone == NONE },
        Fault::Denied,
    )?;
    copy(p, 1, KEY)?;
    p.emit([kind, p.get(34), p.get(35)])?;
    p.emit([NONE; 16])?;
    p.fill(19, tone);
    Ok(())
}

fn project(p: &mut Page) -> Check {
    require(p.len() == 37, Fault::Invalid)?;
    header(p)?;
    if p.get(9) == 1 {
        return witness(p);
    }
    if p.get(14) == 0 {
        return Ok(());
    }
    voice(p)?;
    copy(p, 1, PACKET)
}

// A submitted log can contain only detached packets. A witness's speech
// fields, including the original actor, are absent even with direct hearing.
fn packet(p: &Page) -> Check {
    header(p)?;
    if p.get(9) == 0 {
        return voice(p);
    }
    let kind = p.get(14);
    require(kind == 2 || kind == 3, Fault::Denied)?;
    require(p.get(16) == p.get(6), Fault::Conflict)?;
    let tone = p.get(20);
    require(
        if kind == 2 { tone < 6 } else { tone == NONE },
        Fault::Denied,
    )?;
    blank(p, 17, 20)?;
    blank(p, 21, 33)
}

fn same(p: &Page, start: u32, size: u32) -> bool {
    for i in 0..size {
        if p.get(start + i) != p.get(1 + i) {
            return false;
        }
    }
    true
}

// Slots are append-only. A key bound to a different recording is a conflict.
fn lookup(p: &Page, n: u32) -> Check<u32> {
    let mut found = n;
    for i in 0..n {
        let row = LOG + RECORD * i;
        if same(p, row, KEY) {
            require(found == n, Fault::Duplicate)?;
            require(same(p, row, PACKET), Fault::Conflict)?;
            found = i;
        }
    }
    Ok(found)
}

// Labels are closed byte strings, never instructions. Even a matching first
// byte must have the exact length. Only the receiving game expands the phrase.
fn select(p: &Page) -> (u32, u32) {
    let partial = p.get(9) == 1;
    let fallback = if partial { MURMUR } else { READY };
    if p.get(65) > p.get(13) {
        return (fallback, 4);
    }
    if p.get(66) == 0 {
        return (fallback, 1);
    }
    if !same(p, 33, PACKET) {
        return (fallback, 5);
    }
    if p.get(67) == 0 {
        return (fallback, 2);
    }
    let label = p.get(68);
    if p.get(67) != 1 || !matches!(label, 65 | 66) {
        return (fallback, 3);
    }
    if partial {
        return (MURMUR, 6);
    }
    (if label == 65 { FIRST } else { SECOND }, 0)
}

fn present(p: &mut Page) -> Check {
    require(p.len() >= LOG, Fault::Invalid)?;
    let n = p.get(69);
    require(n <= 32 && p.len() == LOG + RECORD * n, Fault::Capacity)?;
    require(p.get(66) <= 1, Fault::Invalid)?;
    packet(p)?;
    let slot = lookup(p, n)?;
    copy(p, 1, PACKET)?;
    p.put(slot)?;
    if slot < n {
        return copy(p, LOG + slot * RECORD + PACKET, 2);
    }
    require(n < 32, Fault::Capacity)?;
    let (phrase, cause) = select(p);
    p.emit([phrase, cause])
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() > 0, Fault::Invalid)?;
    match p.get(0) {
        0 => project(p),
        1 => present(p),
        _ => Err(Fault::Invalid),
    }
}
