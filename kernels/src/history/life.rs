//! VID-01. Use signed pairs for dates before the epoch and long lives.
//! Unknown birth means a supplied position without invented birthdays.
use super::calendar::{Calendar, DAY};
use crate::rules::{Call, Check, Fault, NONE, require};

use crate::rules::stages::{STEPS, care_need, step};
fn time(c: &mut Call) -> Check<i64> {
    let at = (u64::from(c.next()?) | (u64::from(c.next()?) << 32)) as i64;
    require(at.unsigned_abs() < (1u64 << 53), Fault::Range)?;
    Ok(at)
}
fn position(c: &mut Call, birth: i64, age: u32, index: usize) -> Check {
    let [_, stage, care, mobility, work, cognition] = STEPS[index];
    let dependency = care_need(index);
    c.emit([
        birth as u32,
        (birth >> 32) as u32,
        age,
        index as u32,
        stage,
        dependency,
        care,
        mobility,
        work,
        cognition,
    ])
}
struct Timeline<'a> {
    calendar: &'a Calendar,
    from: i64,
    to: i64,
    birth: (i64, u32, u32),
}
impl Timeline<'_> {
    fn year(&self, t: i64) -> Check<i64> {
        let y = self.calendar.date(t).0;
        require(i32::try_from(y).is_ok(), Fault::Range)?;
        Ok(y)
    }
    fn age(&self) -> Check<u32> {
        let y = self.year(self.to)?;
        if y == self.birth.0 {
            return Ok(0);
        }
        let day = self.calendar.anniversary((y, self.birth.1, self.birth.2))?;
        let n = y - self.birth.0 - i64::from(self.to.div_euclid(DAY) < day);
        u32::try_from(n).map_err(|_| Fault::Range)
    }
    fn events(&self, c: &mut Call) -> Check {
        let begin = self.year(self.from)?.max(self.birth.0 + 1);
        let end = self.year(self.to)?;
        require(end - begin < 64, Fault::Capacity)?;
        let mut rows = [[0; 5]; 41];
        let mut n = 0;
        for year in begin..=end {
            let nominal = (year, self.birth.1, self.birth.2);
            let Ok(day) = self.calendar.anniversary(nominal) else {
                continue;
            };
            let instant = day.checked_mul(DAY).ok_or(Fault::Range)?;
            if instant <= self.from || instant > self.to {
                continue;
            }
            let skipped = u32::from(self.calendar.date(instant) != nominal);
            let (lo, hi) = (instant as u32, (instant >> 32) as u32);
            require(n < rows.len(), Fault::Capacity)?;
            rows[n] = [0, lo, hi, year as u32, skipped];
            n += 1;
            let age = (year - self.birth.0) as u32;
            let index = step(age);
            if STEPS[index][0] == age {
                require(n < rows.len(), Fault::Capacity)?;
                rows[n] = [1, lo, hi, index as u32, 0];
                n += 1
            }
        }
        c.put(n as u32)?;
        for &r in &rows[..n] {
            c.emit(r)?
        }
        Ok(())
    }
}
pub(super) fn advance(c: &mut Call) -> Check {
    let calendar = Calendar::read(c)?;
    let (from, to) = (time(c)?, time(c)?);
    require(from <= to, Fault::Time)?;
    let certainty = c.range(0, 2)?;
    c.put(certainty)?;
    let (a, b, index) = (time(c)?, time(c)?, c.next()?);
    if certainty == 2 {
        require(
            a == 0 && b == 0 && (index as usize) < STEPS.len(),
            Fault::Invalid,
        )?;
        position(c, 0, NONE, index as usize)?;
        return c.put(0);
    }
    require(
        index == NONE && a <= b && (certainty != 0 || a == b),
        Fault::Invalid,
    )?;
    require(b - a < 1i64 << 53, Fault::Range)?;
    let born = a + (b - a) / 2;
    require(born <= from, Fault::Time)?;
    let life = Timeline {
        calendar: &calendar,
        from,
        to,
        birth: calendar.date(born),
    };
    require(i32::try_from(life.birth.0).is_ok(), Fault::Range)?;
    let age = life.age()?;
    position(c, born, age, step(age))?;
    life.events(c)
}
