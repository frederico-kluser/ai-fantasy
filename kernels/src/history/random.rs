//! TEM-02. Distinct draw addresses are independent even at the same instant.
use crate::{
    draws::{Key, philox},
    rules::{Call, Check, Fault, List, NONE, require},
};
pub(super) fn block(c: &mut Call) -> Check {
    let key = Key(c.next()?, c.next()?);
    let counter = [c.next()?, c.next()?, c.next()?, c.next()?];
    c.emit(philox(counter, key))
}

fn weight(items: List) -> Check<u32> {
    let mut sum = 0u64;
    for i in 0..items.n {
        sum += items.at(i, 0) as u64
    }
    require((1..=1 << 31).contains(&sum), Fault::Range)?;
    Ok(sum as u32)
}

fn pick(items: List, mut slot: u32) -> u32 {
    for i in 0..items.n {
        let mass = items.at(i, 0);
        if slot < mass {
            return i;
        }
        slot -= mass;
    }
    slot
}

fn address(c: &mut Call) -> Check<[u32; 4]> {
    let domain = c.range(0, 5)?;
    let purpose = c.range(0, 255)?;
    let cause = c.range(0, 0xffffff)?;
    let entity = c.next()?;
    let second = c.next()?;
    let position = c.range(0, 65535)?;
    Ok([
        0x4000_0000 | (position << 8) | domain,
        (cause << 8) | purpose,
        entity,
        second,
    ])
}

pub(super) fn roll(c: &mut Call) -> Check {
    let key = Key(c.next()?, c.next()?);
    let mut counter = address(c)?;
    let limit = c.range(1, 64)?;
    let uniform = c.range(0, 1 << 31)?;
    let weights = c.table(1)?;
    require((uniform == 0) == (weights.n > 0), Fault::Invalid)?;
    let bound = if uniform == 0 {
        weight(weights)?
    } else {
        uniform
    };
    let draw = key.draw(counter, bound, limit).ok_or(Fault::Rejected)?;
    let position = (counter[0] >> 8) & 65535;
    let next = if position < 65535 { position + 1 } else { NONE };
    let cap = (1u64 << 32) - (1u64 << 32) % bound as u64;
    counter[0] |= draw.attempt << 24;
    c.emit([
        pick(weights, draw.value),
        draw.word,
        draw.attempt,
        bound,
        cap as u32,
        (cap >> 32) as u32,
        next,
    ])?;
    c.emit(counter)
}
