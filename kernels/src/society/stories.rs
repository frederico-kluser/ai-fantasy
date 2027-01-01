//! FUT-14. One indexed biography slice, contract and private proposition.
//! Emit only authorized explanations. No state or draw cursor is advanced.
use crate::{Check, Fault, Page, require};

const NONE: u32 = u32::MAX;
const PAY: u32 = 24;
const HIRE: u32 = 280;
const NEWS: u32 = 728;
const REPLY: u32 = 952;
const DECISION: u32 = 28;
const SIZE: u32 = 42;
const DEBT: u32 = 1;
const BREACH: u32 = 2;
const REFUSAL: u32 = 3;
const CONTESTED: u32 = 4;

impl Page {
    fn input(&self, i: u32) -> Check<u32> {
        require(i < self.len() && i < 1517, Fault::Invalid)?;
        Ok(self.get(i))
    }
    fn draft(&self, i: u32) -> Check<u32> {
        require(i < self.written() && i < 1517, Fault::Conflict)?;
        Ok(self.output(i))
    }
    fn assign(&mut self, i: u32, x: u32) -> Check {
        require(i < self.written() && i < 1517, Fault::Conflict)?;
        self.fill(i, x);
        Ok(())
    }
}

fn private(p: &Page, owner: u32) -> Check<bool> {
    let viewer = p.input(0)?;
    Ok(viewer == NONE || viewer == owner)
}

// The biography has already applied its role index and disclosure masks.
// A matching confirmed job is context, never a cause of a refusal.
fn employment(p: &Page) -> Check<u32> {
    let count = p.input(21)?;
    require(count <= 64, Fault::Capacity)?;
    let subject = p.input(4)?;
    let employer = p.input(16)?;
    let place = p.input(17)?;
    let start = p.input(18)?;
    if p.input(15)? != subject || employer == NONE {
        return Ok(NONE);
    }
    for i in 0..count {
        let k = HIRE + 7 * i;
        let matched = (p.input(k)? == 2)
            & (p.input(k + 1)? == start)
            & (p.input(k + 3)? == place)
            & (p.input(k + 4)? == subject)
            & (p.input(k + 5)? == employer);
        if matched {
            return Ok(k);
        }
    }
    Ok(NONE)
}

fn context(p: &mut Page, k: u32, row: u32) -> Check {
    require(k < NEWS && row < 32 * SIZE, Fault::Invalid)?;
    let at = p.draft(row + 1)?;
    let end = p.input(k + 2)?.min(p.input(19)?);
    if at >= p.input(18)? && at < end {
        p.assign(row + 5, p.input(16)?)?;
        p.assign(row + 6, p.input(17)?)?;
        p.assign(row + 7, p.input(18)?)?;
        if p.input(0)? == NONE {
            p.assign(row + 8, p.input(k + 6)?)?;
        }
    }
    Ok(())
}

fn finalize(p: &mut Page, job: u32) -> Check {
    require(p.written() % SIZE == 0, Fault::Conflict)?;
    for i in 0..p.written() / SIZE {
        let row = i * SIZE;
        if job != NONE {
            context(p, job, row)?;
        }
        rank(p, row)?;
    }
    Ok(())
}

fn begin(p: &mut Page, kind: u32, start: u32, end: u32, owner: u32) -> Check {
    require(p.written() < 32 * SIZE, Fault::Capacity)?;
    p.emit([kind, start, end, p.input(4)?, owner])?;
    p.emit([NONE; 4])
}

fn id(p: &mut Page, k: u32) -> Check {
    if p.input(0)? == NONE {
        p.emit([p.input(k)?, p.input(k + 1)?])
    } else {
        p.emit([NONE; 2])
    }
}

// The requested pattern comes first. Ties use kind, newest end,
// then the canonical projected evidence, independent of insertion order.
fn earlier(p: &Page, a: u32, b: u32) -> Check<bool> {
    let preferred = p.input(3)?;
    let left = p.draft(a)?;
    let right = p.draft(b)?;
    if left != right {
        return Ok(left == preferred || (right != preferred && left < right));
    }
    if p.draft(a + 2)? != p.draft(b + 2)? {
        return Ok(p.draft(a + 2)? > p.draft(b + 2)?);
    }
    for i in 1..SIZE {
        let x = p.draft(a + i)?;
        let y = p.draft(b + i)?;
        if x != y {
            return Ok(x < y);
        }
    }
    Ok(false)
}

fn rank(p: &mut Page, mut k: u32) -> Check {
    while k >= SIZE {
        let prev = k - SIZE;
        if !earlier(p, k, prev)? {
            break;
        }
        for j in 0..SIZE {
            let x = p.draft(k + j)?;
            p.assign(k + j, p.draft(prev + j)?)?;
            p.assign(prev + j, x)?;
        }
        k = prev;
    }
    Ok(())
}

struct Balance {
    remaining: u32,
    due: u32,
    paid: u32,
}

fn financial(p: &mut Page, kind: u32, from: u32, b: &Balance) -> Check {
    let end = b.paid.min(p.input(2)?);
    begin(p, kind, from, end, p.input(5)?)?;
    let sale = if p.input(0)? == NONE {
        p.input(23)?
    } else {
        NONE
    };
    p.emit([b.remaining, b.due, sale])?;
    id(p, 9)?;
    p.emit([NONE; 28])
}

fn debt(p: &mut Page) -> Check {
    if !private(p, p.input(4)?)? && !private(p, p.input(5)?)? {
        return Ok(());
    }
    let issued = p.input(6)?;
    let cut = p.input(2)?;
    if issued > cut {
        return Ok(());
    }
    let mut b = Balance {
        remaining: p.input(7)?,
        due: p.input(8)?,
        paid: NONE,
    };
    for i in 0..p.input(20)? {
        let k = PAY + 4 * i;
        let at = p.input(k)?;
        if at > cut {
            break;
        }
        b = Balance {
            remaining: p.input(k + 1)?,
            due: p.input(k + 2)?,
            paid: p.input(k + 3)?,
        };
    }
    if b.paid < p.input(1)? {
        return Ok(());
    }
    financial(p, DEBT, issued, &b)?;
    if b.remaining > 0 && cut > b.due {
        financial(p, BREACH, b.due + 1, &b)?;
    }
    Ok(())
}

fn path(p: &mut Page, k: u32) -> Check {
    for i in 0..6 {
        p.put(p.input(k + i)?)?;
    }
    if p.input(0)? != NONE {
        return p.emit([NONE; 8]);
    }
    for i in 6..14 {
        p.put(p.input(k + i)?)?;
    }
    Ok(())
}

fn used(p: &Page, k: u32) -> Check<bool> {
    let mut i = REPLY;
    while i < k {
        let mut same = true;
        for j in 0..DECISION {
            same &= p.input(i + j)? == p.input(k + j)?;
        }
        if same {
            return Ok(true);
        }
        i += DECISION;
    }
    Ok(false)
}

// Exclude financial insufficiency and deadline refusals. The private
// assessment must cross the threshold with no other social modifier.
fn disposition(p: &Page, k: u32) -> Check<bool> {
    if p.input(k + 5)? != 12 || p.input(k + 6)? <= p.input(k)? || p.input(k + 7)? == 0 {
        return Ok(false);
    }
    for i in 8..11 {
        if p.input(k + i)? != 0 {
            return Ok(false);
        }
    }
    if p.input(k + 18)? != 11 || p.input(k + 19)? != 12 {
        return Ok(false);
    }
    Ok((p.input(k + 21)? as i32) < 0 && (p.input(k + 22)? as i32) <= -3000)
}

fn binding(p: &Page, k: u32) -> Check<bool> {
    if p.input(k + 3)? != p.input(11)? || p.input(k + 4)? != p.input(4)? {
        return Ok(false);
    }
    if p.input(k + 24)? != p.input(k + 26)? || p.input(k + 25)? != p.input(k + 27)? {
        return Ok(false);
    }
    for j in 0..4 {
        if p.input(k + 11 + j)? != p.input(11 + j)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn linked(p: &Page, k: u32, r: u32) -> Check<bool> {
    let received = p.input(r + 1)?;
    if received < p.input(1)? || received >= p.input(k)? {
        return Ok(false);
    }
    if p.input(r + 4)? != 2 || p.input(r)? != p.input(k + 15)? {
        return Ok(false);
    }
    if received != p.input(k + 20)? || p.input(k + 23)? > p.input(k)? {
        return Ok(false);
    }
    Ok(p.input(r + 6)? == p.input(k + 16)? && p.input(r + 7)? == p.input(k + 17)?)
}

fn refusal(p: &mut Page, k: u32) -> Check {
    let at = p.input(k)?;
    if at < p.input(1)? || at > p.input(2)? {
        return Ok(());
    }
    let receipt = p.input(k + 15)?;
    if !(1..=16).contains(&receipt) || !binding(p, k)? {
        return Ok(());
    }
    let r = NEWS + 14 * (receipt - 1);
    if !linked(p, k, r)? || !disposition(p, k)? || used(p, k)? {
        return Ok(());
    }
    begin(p, REFUSAL, p.input(r + 1)?, at, p.input(11)?)?;
    p.emit([p.input(k + 21)?, NONE, NONE])?;
    id(p, k + 1)?;
    path(p, r)?;
    p.emit([NONE; 14])
}

fn current(p: &Page, k: u32) -> Check<bool> {
    let at = p.input(k + 1)?;
    if p.input(k)? == 0 || at < p.input(1)? || at > p.input(2)? {
        return Ok(false);
    }
    if p.input(k + 2)? == NONE || p.input(k + 4)? == 0 {
        return Ok(false);
    }
    let mut other = k + 14;
    while other < REPLY {
        if replaces(p, k, other)? {
            return Ok(false);
        }
        other += 14;
    }
    Ok(true)
}

fn replaces(p: &Page, k: u32, other: u32) -> Check<bool> {
    if p.input(other)? == 0 || p.input(other + 1)? > p.input(2)? {
        return Ok(false);
    }
    if p.input(other + 5)? == p.input(k)? {
        return Ok(true);
    }
    let source = p.input(k + 3)?;
    let same = source == p.input(other + 3)?;
    Ok(same && (source != NONE || p.input(k + 4)? == p.input(other + 4)?))
}

fn opposition(p: &mut Page, a: u32, b: u32) -> Check {
    if !current(p, b)? {
        return Ok(());
    }
    if (p.input(a + 4)? == 1) == (p.input(b + 4)? == 1) {
        return Ok(());
    }
    begin(p, CONTESTED, p.input(a + 1)?, p.input(b + 1)?, p.input(11)?)?;
    p.emit([NONE; 5])?;
    path(p, a)?;
    path(p, b)
}

fn social(p: &mut Page) -> Check {
    if !private(p, p.input(11)?)? || p.input(12)? != p.input(4)? {
        return Ok(());
    }
    if p.input(13)? != p.input(9)? || p.input(14)? != p.input(10)? {
        return Ok(());
    }
    for i in 0..p.input(22)? {
        refusal(p, REPLY + DECISION * i)?;
    }
    for i in 0..16 {
        let a = NEWS + 14 * i;
        if !current(p, a)? {
            continue;
        }
        for j in i + 1..16 {
            opposition(p, a, NEWS + 14 * j)?;
        }
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() == REPLY + DECISION * 8, Fault::Invalid)?;
    require(
        p.input(1)? <= p.input(2)? && p.input(2)? != NONE,
        Fault::Time,
    )?;
    require((1..=4).contains(&p.input(3)?), Fault::Unknown)?;
    require(
        p.input(20)? <= 64 && p.input(21)? <= 64 && p.input(22)? <= 8,
        Fault::Capacity,
    )?;
    let job = employment(p)?;
    debt(p)?;
    social(p)?;
    finalize(p, job)
}
