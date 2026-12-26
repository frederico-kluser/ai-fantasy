//! VID-04 and VID-05. Civil age and inherited variation only depend on
//! the dated cohort. Recorded roles never rewrite biological ancestry.
mod birth;
mod care;
mod kin;
mod plan;
mod roles;
use crate::{
    draws::Key,
    rules::{
        Call, Check, Fault, List, NONE, Rule,
        calendar::{Calendar, DAY},
        require,
        stages::{STEPS, care_need, step},
    },
};
const UNKNOWN: i64 = i64::MIN;
fn members(mask: u32) -> impl Iterator<Item = u32> {
    let mut m = mask;
    core::iter::from_fn(move || {
        if m == 0 {
            return None;
        }
        let i = m.trailing_zeros();
        m &= m - 1;
        Some(i)
    })
}
fn mask(n: u32) -> u32 {
    NONE >> (32 - n)
}
fn birth(l: List, i: u32, until: u32) -> Check<i64> {
    let (a, b) = (l.at(i, 0), l.at(i, 1));
    if a == 0 && b == 0x80000000 {
        return Ok(UNKNOWN);
    }
    let t = (u64::from(a) | (u64::from(b) << 32)) as i64;
    require(
        t.unsigned_abs() < 1 << 53 && t <= until as i64,
        Fault::Range,
    )?;
    Ok(t)
}
#[inline(never)]
fn position(calendar: &Calendar, t: i64, now: i64, unknown: u32) -> Check<usize> {
    if t == UNKNOWN {
        require(unknown < 16, Fault::Denied)?;
        return Ok(unknown as usize);
    }
    require(t <= now, Fault::Denied)?;
    let (y, m, d) = calendar.date(t);
    let year = calendar.date(now).0;
    require(
        i32::try_from(y).is_ok() && i32::try_from(year).is_ok(),
        Fault::Range,
    )?;
    if year == y {
        return Ok(0);
    }
    let at = calendar.anniversary((year, m, d))?;
    let age = year - y - i64::from(now.div_euclid(DAY) < at);
    Ok(step(u32::try_from(age).map_err(|_| Fault::Range)?))
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    let calendar = Calendar::read(c)?;
    let key = Key(c.next()?, c.next()?);
    let since = c.next()?;
    let until = c.next()?;
    require(since <= until, Fault::Time)?;
    match code {
        Rule::Kinship => kin::run(c, &calendar, key, since, until),
        Rule::Births => birth::run(c, &calendar, key, since, until),
        _ => Err(Fault::Unknown),
    }
}
