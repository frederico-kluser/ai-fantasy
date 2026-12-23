//! TEM-01. Version changes skip dates, never rewrite earlier instants.
//! Signed instants and years on the wire. Internal ordinals use i64.
use crate::rules::{Call, Check, Fault, List, NONE, require};

pub(crate) const DAY: i64 = 86400;
type Date = (i64, u32, u32);
#[derive(Clone, Copy)]
struct Version {
    id: u32,
    start: i64,
    months: List,
    days: i64,
    origin: i64,
}
fn date(c: &mut Call) -> Check<Date> {
    Ok((
        c.next()? as i32 as i64,
        c.range(1, 65535)?,
        c.range(1, 65535)?,
    ))
}

#[cfg(feature = "history")]
fn seconds(day: i64) -> Check<u32> {
    let n = day.checked_mul(DAY).ok_or(Fault::Range)?;
    Ok(i32::try_from(n).map_err(|_| Fault::Range)? as u32)
}
#[cfg(feature = "history")]
fn instant(c: &mut Call) -> Check<i64> {
    Ok(c.next()? as i32 as i64)
}

impl Version {
    #[inline(never)]
    fn read(c: &mut Call) -> Check<Self> {
        let id = c.range(0, NONE - 1)?;
        let start = c.range(0, 24855)? as i64;
        let anchor = date(c)?;
        let months = c.table(1)?;
        require(months.n > 0, Fault::Invalid)?;
        let mut days = 0i64;
        for i in 0..months.n {
            let n = months.at(i, 0);
            require((1..=65535).contains(&n), Fault::Range)?;
            days += n as i64
        }
        let mut v = Self {
            id,
            start,
            months,
            days,
            origin: 0,
        };
        let (day, valid) = v.absolute(anchor);
        require(valid, Fault::Invalid)?;
        v.origin = day - start;
        Ok(v)
    }
    // A missing day maps to the first day of the next month and valid=false.
    #[inline(never)]
    fn absolute(self, (year, month, day): Date) -> (i64, bool) {
        let mut start = (year - 1) * self.days - self.origin;
        for i in 0..(month - 1).min(self.months.n) {
            start += self.months.at(i, 0) as i64
        }
        if month > self.months.n {
            return (start, false);
        }
        let days = self.months.at(month - 1, 0);
        (start + (day - 1).min(days) as i64, day <= days)
    }
    #[inline(never)]
    fn civil(self, day: i64) -> Date {
        let index = self.origin + day;
        let year = index.div_euclid(self.days) + 1;
        let mut offset = index.rem_euclid(self.days);
        let mut m = 0;
        while offset >= self.months.at(m, 0) as i64 {
            offset -= self.months.at(m, 0) as i64;
            m += 1
        }
        (year, m + 1, offset as u32 + 1)
    }
}

pub(crate) struct Calendar {
    versions: [Version; 12],
    count: usize,
}
impl Calendar {
    pub(crate) fn read(c: &mut Call) -> Check<Self> {
        let count = c.range(1, 12)? as usize;
        let first = Version::read(c)?;
        require(first.start == 0, Fault::Time)?;
        let mut versions = [first; 12];
        for i in 1..count {
            let v = Version::read(c)?;
            let last = versions[i - 1];
            require(v.start > last.start, Fault::Time)?;
            require(v.civil(v.start) > last.civil(v.start - 1), Fault::Time)?;
            require(!(0..i).any(|j| versions[j].id == v.id), Fault::Duplicate)?;
            versions[i] = v;
        }
        Ok(Self { versions, count })
    }
    fn at(&self, day: i64) -> Version {
        let mut i = self.count - 1;
        while i > 0 && self.versions[i].start > day {
            i -= 1
        }
        self.versions[i]
    }
    pub(crate) fn date(&self, second: i64) -> Date {
        let day = second.div_euclid(DAY);
        self.at(day).civil(day)
    }
    #[cfg(feature = "history")]
    fn inverse(&self, d: Date, id: u32) -> Check<(u32, u32)> {
        for v in &self.versions[..self.count] {
            let (day, exact) = v.absolute(d);
            if (id == NONE || id == v.id) && exact && self.at(day).id == v.id {
                return Ok((seconds(day)?, v.id));
            }
        }
        Err(Fault::Missing)
    }
    pub(crate) fn anniversary(&self, d: Date) -> Check<i64> {
        let mut last = None;
        for i in 0..self.count {
            let v = self.versions[i];
            let first = (d.0 - 1) * v.days - v.origin;
            let lo = if i == 0 { first } else { first.max(v.start) };
            let mut end = first + v.days;
            if i + 1 < self.count {
                end = end.min(self.versions[i + 1].start)
            }
            if lo >= end {
                continue;
            }
            last = Some(end - 1);
            let at = v.absolute(d).0.max(lo);
            if at < end {
                return Ok(at);
            }
        }
        last.ok_or(Fault::Missing)
    }
}

#[cfg(feature = "history")]
fn birthday(calendar: &Calendar, c: &mut Call) -> Check {
    let born = calendar.date(instant(c)?);
    let year = instant(c)?;
    require(year >= born.0, Fault::Time)?;
    if year == born.0 {
        return Ok(());
    }
    let d = (year, born.1, born.2);
    let Ok(day) = calendar.anniversary(d) else {
        return Ok(());
    };
    let v = calendar.at(day);
    let actual = v.civil(day);
    c.emit([
        seconds(day)?,
        year as u32,
        actual.1,
        actual.2,
        (actual != d) as u32,
        v.id,
    ])
}
#[cfg(feature = "history")]
fn age(calendar: &Calendar, c: &mut Call) -> Check {
    let birth = instant(c)?;
    let now = instant(c)?;
    require(now >= birth, Fault::Time)?;
    let (year, m, d) = calendar.date(birth);
    let current = calendar.date(now).0;
    if year == current {
        return c.put(0);
    }
    let anniversary = calendar.anniversary((current, m, d))?;
    let years = current - year - i64::from(now.div_euclid(DAY) < anniversary);
    c.put(u32::try_from(years).map_err(|_| Fault::Range)?)
}
#[cfg(feature = "history")]
fn deadline(calendar: &Calendar, c: &mut Call) -> Check {
    let signed = instant(c)?;
    let v = calendar.at(signed.div_euclid(DAY));
    let (due, exact) = v.absolute(date(c)?);
    require(exact, Fault::Missing)?;
    let time = seconds(due)?;
    require(time as i32 as i64 >= signed, Fault::Time)?;
    c.emit([time, v.id])
}

#[cfg(feature = "history")]
pub(crate) fn query(c: &mut Call) -> Check {
    let calendar = Calendar::read(c)?;
    match c.next()? {
        0 => {
            let at = instant(c)?;
            let v = calendar.at(at.div_euclid(DAY));
            let (year, m, d) = v.civil(at.div_euclid(DAY));
            let y = i32::try_from(year).map_err(|_| Fault::Range)?;
            c.emit([y as u32, m, d, at.rem_euclid(DAY) as u32, v.id])
        }
        1 => {
            let (s, id) = calendar.inverse(date(c)?, c.next()?)?;
            c.emit([s, id])
        }
        2 => birthday(&calendar, c),
        3 => age(&calendar, c),
        4 => deadline(&calendar, c),
        _ => Err(Fault::Invalid),
    }
}
