//! FUT-12. One speaker's recall or one listener's private proposition.
//! Technical lineage never participates in the support calculation.
use crate::{Check, Fault, Page, require};

const NONE: u32 = u32::MAX;
const HEAD: u32 = 8;
const ROW: u32 = 24;
const SUMMARY: u32 = 6;
const RETRACT: u32 = 6;
const CORRECT: u32 = 7;

impl Page {
    fn input(&self, i: u32) -> Check<u32> {
        require(i < self.len() && i < 1517, Fault::Invalid)?;
        Ok(self.get(i))
    }

    fn draft(&self, i: u32) -> Check<u32> {
        require(i < self.written(), Fault::Conflict)?;
        Ok(self.output(i))
    }

    fn assign(&mut self, i: u32, n: u32) -> Check {
        require(i < self.written(), Fault::Conflict)?;
        self.fill(i, n);
        Ok(())
    }
}

// A witness can omit or distort a remembered explanation, but cannot invent
// details missing from a rumor. The choice of mode is a registered intention.
fn allegation(p: &Page, style: u32) -> Check<u32> {
    let remembered = p.input(6)?;
    if style == RETRACT && p.input(5)? == RETRACT {
        return Ok(0);
    }
    require((1..=3).contains(&remembered), Fault::Denied)?;
    match style {
        1 | 2 | CORRECT => Ok(remembered),
        3..=5 => {
            require(remembered == 3, Fault::Denied)?;
            Ok(2)
        }
        RETRACT => Ok(0),
        _ => Err(Fault::Invalid),
    }
}

fn speak(p: &mut Page) -> Check {
    require(p.len() == 29, Fault::Invalid)?;
    require(p.input(25)? == 3 && p.input(27)? > 0, Fault::Denied)?;
    require(
        p.input(24)? == p.input(19)? && p.input(26)? == p.input(16)?,
        Fault::Denied,
    )?;
    let at = p.input(23)?;
    let age = at.checked_sub(p.input(3)?).ok_or(Fault::Time)?;
    require((1..=604800).contains(&age), Fault::Time)?;
    require(p.input(8)? <= 10000, Fault::Range)?;
    let fidelity = p.input(8)? * 8000 / 10000;
    require(fidelity >= 3000, Fault::Denied)?;
    let style = p.input(28)?;
    let version = allegation(p, style)?;
    let mut source = p.input(7)?;
    if style == 2 || fidelity < 5000 {
        source = NONE;
    }
    if style >= RETRACT {
        require(source != NONE, Fault::Denied)?;
        require(
            source == p.input(19)? || p.input(5)? == style,
            Fault::Denied,
        )?;
    }
    for i in 21..25 {
        p.put(p.input(i)?)?;
    }
    p.emit([style, version, source, fidelity, p.input(20)?, p.input(3)?])?;
    for i in 11..19 {
        p.put(p.input(i)?)?;
    }
    Ok(())
}

fn own(p: &Page, k: u32) -> Check {
    require(
        p.input(k + 3)? == p.input(2)? && p.input(k + 6)? == p.input(2)?,
        Fault::Denied,
    )?;
    require(p.input(k + 10)? == p.input(2)?, Fault::Conflict)?;
    for i in 0..2 {
        require(p.input(k + i)? == p.input(k + 11 + i)?, Fault::Conflict)?;
    }
    require(p.input(k + 8)? == 0 && p.input(k + 9)? == 0, Fault::Invalid)?;
    require(
        p.input(k + 18)? == 0 && matches!(p.input(k + 23)?, 512 | 257 | 260),
        Fault::Denied,
    )?;
    require(p.input(k + 21)? == 0, Fault::Invalid)
}

fn heard(p: &Page, k: u32) -> Check {
    require(
        p.input(k + 18)? == 1 && p.input(k + 23)? == 0,
        Fault::Denied,
    )?;
    require(
        p.input(k + 19)? == p.input(3)? && p.input(k + 20)? == p.input(k + 3)?,
        Fault::Denied,
    )?;
    require(
        p.input(k + 3)? != p.input(2)? && p.input(k + 3)? != NONE,
        Fault::Denied,
    )?;
    require((1..=16).contains(&p.input(k + 8)?), Fault::Missing)?;
    let age = p
        .input(k + 2)?
        .checked_sub(p.input(k + 9)?)
        .ok_or(Fault::Time)?;
    require((1..=604800).contains(&age), Fault::Time)?;
    if p.input(k + 7)? < 5000 || p.input(k + 4)? == 2 {
        require(p.input(k + 6)? == NONE, Fault::Denied)?;
    }
    Ok(())
}

fn distinct(p: &Page, k: u32) -> Check {
    let mut prior = HEAD;
    while prior < k {
        let same = p.input(prior)? == p.input(k)? && p.input(prior + 1)? == p.input(k + 1)?;
        require(!same, Fault::Duplicate)?;
        require(p.input(prior + 2)? < p.input(k + 2)?, Fault::Time)?;
        prior += ROW;
    }
    Ok(())
}

fn evidence(p: &Page, k: u32) -> Check<u32> {
    distinct(p, k)?;
    for i in 0..3 {
        require(p.input(k + 15 + i)? == p.input(3 + i)?, Fault::Denied)?;
    }
    let fidelity = p.input(k + 7)?;
    let trust = p.input(k + 21)? as i32;
    require((3000..=10000).contains(&fidelity), Fault::Range)?;
    require(trust.unsigned_abs() <= 10000, Fault::Range)?;
    let style = p.input(k + 4)?;
    let version = p.input(k + 5)?;
    require(style <= CORRECT && version <= 3, Fault::Invalid)?;
    require((style == RETRACT) == (version == 0), Fault::Conflict)?;
    if style == 0 {
        own(p, k)?;
        return Ok(fidelity);
    }
    heard(p, k)?;
    if style == RETRACT {
        return Ok(0);
    }
    let credibility = (6500 + trust / 4) as u32;
    Ok(fidelity * credibility / 10000)
}

fn row(i: u32) -> u32 {
    HEAD + ROW * i
}
fn slot(i: u32) -> u32 {
    SUMMARY + 3 * i
}

// Substitutions are local to this listener. Invalidating a named origin
// removes older matching anonymous echoes without touching other witnesses.
fn remove(p: &mut Page, i: u32, k: u32) -> Check {
    let target = p.input(k + 22)?;
    require(target > 0 && target <= i, Fault::Missing)?;
    let prior = row(target - 1);
    let source = p.input(k + 6)?;
    require(
        source != NONE && source == p.input(prior + 6)?,
        Fault::Conflict,
    )?;
    require(
        p.input(prior + 4)? != 0 && p.draft(slot(target - 1) + 1)? == 1,
        Fault::Conflict,
    )?;
    let old = p.input(prior + 5)?;
    for j in 0..i {
        let anonymous = p.input(row(j) + 6)? == NONE && p.input(row(j) + 5)? == old;
        if anonymous || j + 1 == target {
            p.assign(slot(j) + 1, 0)?;
        }
    }
    Ok(())
}

fn compare(p: &mut Page, j: u32, k: u32, weight: u32) -> Check<bool> {
    let a = row(j);
    if p.input(k + 4)? == 0 {
        p.assign(slot(j) + 1, 0)?;
        return Ok(true);
    }
    if p.input(a + 4)? == 0 {
        return Ok(false);
    }
    let source = p.input(k + 6)?;
    let same = p.input(k + 5)? == p.input(a + 5)?;
    if p.input(a + 6)? != source || (source == NONE && !same) {
        return Ok(true);
    }
    if same && p.draft(slot(j))? >= weight {
        return Ok(false);
    }
    p.assign(slot(j) + 1, 0)?;
    Ok(true)
}

fn consider(p: &mut Page, i: u32, weight: u32) -> Check {
    let k = row(i);
    let style = p.input(k + 4)?;
    if style >= RETRACT {
        remove(p, i, k)?;
    } else {
        require(p.input(k + 22)? == 0, Fault::Invalid)?;
    }
    if style == RETRACT {
        return Ok(());
    }
    let mut active = true;
    for j in 0..i {
        if p.draft(slot(j) + 1)? == 1 {
            active &= compare(p, j, k, weight)?;
        }
    }
    p.assign(slot(i) + 1, active as u32)
}

fn sum(p: &mut Page, n: u32) -> Check {
    for k in 2..=5 {
        p.assign(k, 0)?;
    }
    let mut hidden = false;
    for i in 0..n {
        if p.draft(slot(i) + 1)? == 0 {
            continue;
        }
        let index = 1 + p.input(row(i) + 5)?;
        if p.input(row(i) + 6)? == NONE {
            hidden = true;
        } else {
            p.assign(index, p.draft(index)? + p.draft(slot(i))?)?;
            p.assign(5, p.draft(5)? + 1)?;
        }
    }
    if hidden {
        anonymous(p, n)?;
    }
    Ok(())
}

fn anonymous(p: &mut Page, n: u32) -> Check {
    for i in 0..n {
        let index = 1 + p.input(row(i) + 5)?;
        if p.draft(slot(i) + 1)? == 1 && p.draft(index)? == 0 {
            p.assign(index, p.draft(slot(i))?)?;
            p.assign(5, p.draft(5)? + 1)?;
        }
    }
    Ok(())
}

fn winner(p: &Page) -> Check<u32> {
    let mut best = 0;
    let mut next = 0;
    let mut which = 0;
    for version in 1..=3 {
        let score = p.draft(version + 1)?;
        if score > best {
            next = best;
            best = score;
            which = version;
        } else {
            next = next.max(score);
        }
    }
    if best < 3000 || best - next < 1000 {
        return Ok(0);
    }
    Ok(which)
}

fn journal(p: &mut Page) -> Check {
    require(p.len() >= HEAD, Fault::Invalid)?;
    let body = p.len() - HEAD;
    require(body.is_multiple_of(ROW), Fault::Invalid)?;
    let count = body / ROW;
    require(count <= 16, Fault::Capacity)?;
    require(p.input(2)? != NONE && p.input(3)? != NONE, Fault::Invalid)?;
    require(p.input(4)? != 0 || p.input(5)? != 0, Fault::Invalid)?;
    p.emit([0; 6])?;
    for i in 0..count {
        if p.input(row(i) + 2)? > p.input(1)? {
            break;
        }
        let weight = evidence(p, row(i))?;
        p.emit([weight, 0, 0])?;
        consider(p, i, weight)?;
        sum(p, i + 1)?;
        let accepted = winner(p)?;
        if accepted != p.draft(1)? {
            let change = if accepted == 0 { 6 } else { accepted };
            p.assign(slot(i) + 2, change)?;
        }
        p.assign(0, i + 1)?;
        p.assign(1, accepted)?;
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    match p.input(0)? {
        0 => journal(p),
        1 => speak(p),
        _ => Err(Fault::Unknown),
    }
}
