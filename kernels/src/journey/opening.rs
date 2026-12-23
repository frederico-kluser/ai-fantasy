//! The simple fixed-year calibration uses the signed date of birth.
//! A lesson requires its manual, payment and presence at the workshop.
use super::*;
pub(super) struct Class {
    pub method: u32,
    pub tools: u32,
    pub expires: u32,
}
#[derive(Default)]
pub(super) struct Cue {
    pub at: u32,
    pub attachment: u32,
}
impl Class {
    fn practice(c: &mut Call, opening: u32) -> Check<Self> {
        let method = c.range(1, NONE - 1)?;
        let (tool, material, tools, stock) = (c.next()?, c.next()?, c.next()?, c.next()?);
        require(tool != material && tools > 0 && stock > 0, Fault::Funds)?;
        let (retention, rhythm) = (c.range(1, 31536000)?, c.range(0, 10000)?);
        let keep = retention + (u64::from(retention) * u64::from(rhythm) / 10000) as u32;
        let (from, until, time) = (c.next()?, c.next()?, c.range(1, 3600)?);
        let (read, observed, understood) = (c.next()?, c.next()?, c.next()?);
        let (trial, quality) = (c.next()?, c.range(0, 10000)?);
        require(
            read <= opening && trial <= opening && observed == understood,
            Fault::Denied,
        )?;
        let start = trial.checked_sub(time).ok_or(Fault::Time)?;
        require(start >= from.max(read) && trial <= until, Fault::Denied)?;
        require(trial - read < keep, Fault::Time)?;
        let expires = trial.checked_add(keep).ok_or(Fault::Range)?;
        let dex = 2000 + (quality as i32 - 2000) * 1000 / 10000;
        c.emit([trial, 2, dex as u32, expires, stock - 1])?;
        Ok(Self {
            method,
            tools,
            expires,
        })
    }
}
impl Setting {
    pub(super) fn read(c: &mut Call) -> Check<Self> {
        let (owner, birth, year) = (c.next()?, c.next()? as i32, c.range(1, NONE)?);
        let cuts = [c.next()?, c.next()?, c.next()?];
        let finish = c.next()?;
        let topic = c.range(1, NONE)?;
        let (adverse, want) = (c.next()?, c.next()?);
        let trust = c.next()? as i32;
        require(trust.unsigned_abs() <= 10000, Fault::Range)?;
        let (cost, stake, loss) = (c.range(0, 10000)?, c.next()? as i32, c.next()? as i32);
        require(
            stake.unsigned_abs() <= 10000 && loss.unsigned_abs() <= 10000,
            Fault::Range,
        )?;
        let span = c.range(1, 86400)?;
        let open = c.range(0, 1)? == 1;
        require(cuts[0] < cuts[1] && cuts[1] < cuts[2], Fault::Time)?;
        require(finish.checked_sub(cuts[2]) == Some(span), Fault::Time)?;
        let training = Class::practice(c, cuts[0])?;
        let (from, until, hearer) = (c.next()?, c.next()?, c.next()?);
        let audience = c.table(1)?;
        require(from <= finish && finish < until, Fault::Denied)?;
        Ok(Self {
            owner,
            birth,
            year,
            cuts,
            finish,
            topic,
            adverse,
            want,
            trust,
            cost,
            stake,
            loss,
            open,
            training,
            hearer,
            audience,
        })
    }
    pub(super) fn recall(&self, c: &mut Call, t: List) -> Check<Cue> {
        let mut at = NONE;
        let mut age = NONE;
        let mut stimulus = NONE;
        let mut attachment = 0_i32;
        require(t.n == 2, Fault::Invalid)?;
        for i in 0..t.n {
            let when = t.at(i, 1);
            require(
                t.at(i, 2) == i + 1 && t.at(i, 3) == self.topic,
                Fault::Invalid,
            )?;
            require(
                when < self.cuts[0] && (i == 0 || t.at(0, 1) < when),
                Fault::Time,
            )?;
            require(t.at(i, 4) <= 10000, Fault::Range)?;
            if t.at(i, 0) != self.owner {
                continue;
            }
            let elapsed = i64::from(when) - i64::from(self.birth);
            require(elapsed >= 0, Fault::Time)?;
            attachment += (t.at(i, 4) as i32 - attachment) / 4;
            if i == 1 {
                at = when;
                age = u32::try_from(elapsed / i64::from(self.year)).map_err(|_| Fault::Range)?;
                stimulus = t.at(i, 4)
            }
        }
        c.emit([at, age, stimulus, attachment as u32])?;
        Ok(Cue {
            at,
            attachment: attachment as u32,
        })
    }
}
