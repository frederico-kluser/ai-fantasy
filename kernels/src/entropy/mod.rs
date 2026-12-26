//! Exact social simulation primitives used by generation and replay.
use crate::rules::{Call, Check, Fault, NONE, Rule, require};
use crate::streams::{Chance, Key, Options, Streams, fnv};

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Streams => program(c),
        Rule::Clock => clock(c),
        Rule::Text => text(c),
        Rule::Interpolation => interpolate(c),
        _ => Err(Fault::Unknown),
    }
}

fn program(c: &mut Call) -> Check {
    let mut streams = Streams::read(c)?;
    let tick = c.next()?;
    let options = Options::read(c)?;
    let count = c.range(0, 15)?;
    let first = c.reserve(33)?;
    c.put(count)?;
    for _ in 0..count {
        let stream = c.range(0, 7)?;
        let kind = c.range(0, 2)?;
        let key = Key {
            stream,
            purpose: c.next()?,
            target: c.next()?,
        };
        let mut weights = [0u32; 249];
        let dist = match kind {
            0 => Chance::Raw(c.next()?),
            1 => Chance::Test(c.next()?),
            _ => read_weights(c, &mut weights)?,
        };
        let probability = if let Chance::Test(p) = dist { p } else { NONE };
        let draw = streams.roll(key, dist, &options)?;
        draw.emit(c, tick, key, (kind, probability, options.likely))?;
    }
    streams.publish(c, first);
    Ok(())
}

fn read_weights<'a>(c: &mut Call, values: &'a mut [u32]) -> Check<Chance<'a>> {
    let t = c.table(1)?;
    let dst = values.get_mut(..t.n as usize).ok_or(Fault::Capacity)?;
    for (i, w) in dst.iter_mut().enumerate() {
        *w = t.at(i as u32, 0)
    }
    Ok(Chance::Weights(dst))
}

fn clock(c: &mut Call) -> Check {
    let x = crate::light::clock(c.range(0, 1439)?, c.next()?, c.range(0, 15)?);
    c.emit(x)
}
fn text(c: &mut Call) -> Check {
    let input = c.table(1)?;
    for i in 0..input.n {
        require(input.at(i, 0) <= 65535, Fault::Range)?
    }
    let start = c.reserve(4)?;
    let (mut small, mut full, mut n) = (0x811c9dc5, 0xcbf29ce484222325u64, 0);
    for item in char::decode_utf16((0..input.n).map(|i| input.at(i, 0) as u16)) {
        let scalar = item.unwrap_or(char::REPLACEMENT_CHARACTER);
        let mut bytes = [0u8; 4];
        for &b in scalar.encode_utf8(&mut bytes).as_bytes() {
            small = fnv(small, b);
            full = (full ^ b as u64).wrapping_mul(0x100000001b3);
            c.put(b as u32)?;
            n += 1;
        }
    }
    for (i, x) in [small, full as u32, (full >> 32) as u32, n]
        .into_iter()
        .enumerate()
    {
        c.fill(start + i as u32, x)
    }
    Ok(())
}
fn product(a: i64, b: i64) -> Check<i64> {
    let x = a.checked_mul(b).ok_or(Fault::Range)?;
    require(x.unsigned_abs() <= 9_007_199_254_740_991, Fault::Range)?;
    Ok(x / 10_000)
}
fn interpolate(c: &mut Call) -> Check {
    let (a, b, rate) = (
        c.next()? as i32 as i64,
        c.next()? as i32 as i64,
        c.next()? as i32 as i64,
    );
    let (lo, hi) = (c.next()? as i32 as i64, c.next()? as i32 as i64);
    require(b != 0 && lo <= hi, Fault::Range)?;
    let step = product(a - b, rate)?;
    for x in [a / b, a.clamp(lo, hi), product(a, b)?, a - step, b + step] {
        c.put(i32::try_from(x).map_err(|_| Fault::Range)? as u32)?;
    }
    Ok(())
}
