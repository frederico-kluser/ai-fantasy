//! FUT-11. The financial book and a single observer's private evidence
//! are independent frame types. Private readings never access the book.
use crate::{Check, Fault, Page, require};

const HEAD: u32 = 64;
const ROW: u32 = 20;
const PACT: u32 = 10;
const BORROWER: u32 = 5;
const LENDER: u32 = 6;
const PAYROLL: u32 = 7;
const DEBT: u32 = 8;
const RIGHT: u32 = 9;
const LATE: u32 = 10;
const PAID: u32 = 11;
const DELIVERY: u32 = 12;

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

// IDs are consecutive local operation numbers. The last submitted row
// may be an exact replay, even after newer postings or at full capacity.
fn prefix(p: &mut Page) -> Check<u32> {
    require(p.len() >= HEAD, Fault::Invalid)?;
    let body = p.len() - HEAD;
    require(body.is_multiple_of(ROW), Fault::Invalid)?;
    let count = body / ROW;
    let submit = p.input(1)?;
    require(submit <= 1 && submit <= count, Fault::Invalid)?;
    require(count <= 64 + submit, Fault::Capacity)?;
    let mut selected = 0;
    let mut keep = count;
    if submit == 1 {
        let k = p.len() - ROW;
        selected = p.input(k)?;
        require(selected > 0 && selected <= count, Fault::Conflict)?;
        if selected < count {
            let old = HEAD + ROW * (selected - 1);
            identical(p, old, k)?;
            keep -= 1;
        }
    }
    require(keep <= 64, Fault::Capacity)?;
    p.emit([keep, selected])?;
    Ok(keep)
}

fn identical(p: &Page, a: u32, b: u32) -> Check {
    for j in 0..ROW {
        require(p.input(a + j)? == p.input(b + j)?, Fault::Duplicate)?;
    }
    Ok(())
}

// Terms carry the original, proposed and accepted fact of one scene.
fn pact(p: &Page, k: u32) -> Check {
    require(p.input(k)? != p.input(k + 1)?, Fault::Denied)?;
    require(p.input(k + 1)? == p.input(k + 2)?, Fault::Denied)?;
    require(p.input(k + 4)? == 1 && p.input(k + 5)? > 0, Fault::Range)?;
    let due = p.input(k + 6)?;
    require(due > p.input(k + 8)? && due < u32::MAX, Fault::Time)?;
    let first = p.input(k + 9)?;
    let offered = p.input(k + 11)?;
    let version = p.input(k + 7)?;
    let scene = p.input(k + 10)?;
    require(
        scene == p.input(k + 12)? && scene == p.input(k + 14)?,
        Fault::Conflict,
    )?;
    require(first <= offered && offered < p.input(k + 13)?, Fault::Time)?;
    require(
        version > 0 && version <= offered - first + 1,
        Fault::Conflict,
    )?;
    require((version == 1) == (first == offered), Fault::Conflict)
}

fn sale(p: &Page) -> Check {
    for i in 0..5 {
        require(p.input(25 + i)? == p.input(40 + i)?, Fault::Conflict)?;
    }
    require(p.input(45)? > 0 && p.input(56)? > 0, Fault::Invalid)?;
    require(
        p.input(46)? == p.input(11)? && p.input(57)? == p.input(11)?,
        Fault::Denied,
    )?;
    require(p.input(48)? == 1 && p.input(59)? == 1, Fault::Denied)?;
    require(
        p.input(60)? == p.input(45)? && p.input(49)? == 1,
        Fault::Conflict,
    )?;
    require(matches!(p.input(54)?, 4 | 5), Fault::Denied)?;
    require(p.input(55)? == p.input(15)?, Fault::Conflict)
}

fn linkage(p: &Page) -> Check {
    sale(p)?;
    require(
        p.input(50)? == p.input(25)? && p.input(51)? == p.input(26)?,
        Fault::Conflict,
    )?;
    require(
        p.input(52)? == p.input(15)? && p.input(53)? == p.input(16)?,
        Fault::Conflict,
    )?;
    let delivered = p.input(58)?;
    require(
        p.input(18)? <= p.input(47)? && p.input(47)? < delivered,
        Fault::Time,
    )?;
    require(
        delivered <= p.input(33)? && delivered <= p.input(16)?,
        Fault::Time,
    )?;
    for j in 0..3 {
        require(p.input(37 + j)? == 0, Fault::Conflict)?;
    }
    Ok(())
}

fn opening(p: &Page) -> Check<u64> {
    pact(p, PACT)?;
    let employer = p.input(2)?;
    require(
        employer != p.input(10)? && employer != p.input(11)?,
        Fault::Denied,
    )?;
    require(
        p.input(25)? == p.input(13)? && p.input(27)? == p.input(10)?,
        Fault::Conflict,
    )?;
    require(p.input(28)? == p.input(15)?, Fault::Conflict)?;
    require(p.input(3)? <= p.input(18)?, Fault::Time)?;
    require(p.input(31)? == 0, Fault::Duplicate)?;
    require(p.input(32)? <= 1, Fault::Invalid)?;
    let mut total = 0;
    for j in 0..3 {
        require(p.input(7 + j)? == 0, Fault::Conflict)?;
        total += p.input(4 + j)? as u64;
    }
    Ok(total)
}

fn initialize(p: &mut Page) -> Check<u64> {
    let total = opening(p)?;
    p.emit([
        p.input(18)?,
        0,
        p.input(16)?,
        p.input(4)?,
        p.input(5)?,
        p.input(6)?,
    ])?;
    p.emit([0; 6])?;
    if p.input(32)? == 1 {
        linkage(p)?;
        p.assign(2, p.input(33)?)?;
        p.assign(3, 1)?;
        for j in 0..3 {
            p.assign(BORROWER + j, p.input(34 + j)?)?;
        }
        p.assign(DEBT, p.input(15)?)?;
        p.assign(RIGHT, p.input(15)?)?;
        p.assign(DELIVERY, p.input(58)?)?;
        overdue(p)?;
    }
    audit(p, total)?;
    Ok(total)
}

fn audit(p: &Page, total: u64) -> Check {
    let coins = p.draft(BORROWER)? as u64 + p.draft(LENDER)? as u64 + p.draft(PAYROLL)? as u64;
    require(
        coins == total && p.draft(DEBT)? == p.draft(RIGHT)?,
        Fault::Conflict,
    )
}

// The deadline itself is open to payments. Only the next civil second
// can establish arrears, before any cure or extension in that second.
fn overdue(p: &mut Page) -> Check {
    let due = p.draft(4)?;
    let late = p.draft(DEBT)? > 0 && p.draft(2)? > due;
    if late && p.draft(LATE)? == 0 {
        p.assign(LATE, due.checked_add(1).ok_or(Fault::Time)?)?;
    }
    p.assign(13, late as u32)
}

fn transfer(p: &mut Page, from: u32, to: u32, n: u32) -> Check {
    require(n > 0, Fault::Range)?;
    let left = p.draft(from)?.checked_sub(n).ok_or(Fault::Funds)?;
    let credit = p.draft(to)?.checked_add(n).ok_or(Fault::Range)?;
    p.assign(from, left)?;
    p.assign(to, credit)
}

fn extend(p: &mut Page, k: u32) -> Check {
    pact(p, k)?;
    for j in 0..5 {
        require(p.input(k + j)? == p.input(PACT + j)?, Fault::Conflict)?;
    }
    require(p.input(k + 5)? == p.draft(DEBT)?, Fault::Conflict)?;
    require(p.input(k + 6)? > p.draft(4)?, Fault::Time)?;
    require(p.input(k + 8)? == p.draft(2)?, Fault::Time)?;
    require(
        p.input(k + 10)? != p.input(20)? || p.input(k + 9)? != p.input(19)?,
        Fault::Duplicate,
    )?;
    p.assign(4, p.input(k + 6)?)
}

fn settle(p: &mut Page, n: u32) -> Check {
    let left = p.draft(DEBT)?.checked_sub(n).ok_or(Fault::Range)?;
    transfer(p, BORROWER, LENDER, n)?;
    p.assign(DEBT, left)?;
    p.assign(RIGHT, left)?;
    if left == 0 {
        p.assign(PAID, p.draft(2)?)?;
    }
    Ok(())
}

fn decision(p: &mut Page, actor: u32, k: u32) -> Check<u32> {
    let tag = p.input(k + 4)?;
    if tag == 3 {
        require(actor == p.input(2)?, Fault::Denied)?;
        transfer(p, PAYROLL, BORROWER, p.input(k + 5)?)?;
        return Ok(3);
    }
    if tag == 5 {
        require(
            actor == p.input(10)? || actor == p.input(11)?,
            Fault::Denied,
        )?;
        return Ok(5);
    }
    require(p.draft(DEBT)? > 0, Fault::Conflict)?;
    if tag == 4 {
        require(actor == p.input(10)?, Fault::Denied)?;
        extend(p, k + 5)?;
        return Ok(4);
    }
    require(actor == p.input(11)?, Fault::Denied)?;
    payment(p, k, tag)
}

fn payment(p: &mut Page, k: u32, tag: u32) -> Check<u32> {
    let amount = p.input(k + 5)?;
    if tag == 1 {
        settle(p, amount)?;
        return Ok(1);
    }
    require(tag == 2, Fault::Invalid)?;
    require(p.draft(2)? >= p.draft(4)?, Fault::Time)?;
    let owed = p.draft(DEBT)?;
    if p.draft(BORROWER)?.saturating_sub(amount) < owed {
        return Ok(6);
    }
    settle(p, owed)?;
    Ok(2)
}

fn finance(p: &mut Page, n: u32) -> Check {
    let total = initialize(p)?;
    for j in 0..n {
        let k = HEAD + ROW * j;
        require(p.draft(DELIVERY)? > 0, Fault::Missing)?;
        require(p.input(k)? == j + 1, Fault::Conflict)?;
        require(p.input(k + 1)? > p.draft(2)?, Fault::Time)?;
        require(p.input(k + 2)? == p.draft(3)?, Fault::Conflict)?;
        p.assign(2, p.input(k + 1)?)?;
        overdue(p)?;
        let result = decision(p, p.input(k + 3)?, k)?;
        overdue(p)?;
        audit(p, total)?;
        p.assign(3, j + 2)?;
        p.put(result)?;
        for i in 2..14 {
            p.put(p.draft(i)?)?;
        }
    }
    Ok(())
}

// Social rows carry a perceived proposition, never a financial pointer.
// Store the active signed contribution separately from irreversible harm.
fn revise(p: &mut Page, kind: u32) -> Check {
    let personal = p.input(2)? == p.input(7)?;
    match kind {
        1 => p.assign(4, 1000)?,
        2 => {
            p.assign(4, (-1200i32) as u32)?;
            if personal {
                p.assign(6, 1)?;
                p.assign(7, 1)?;
            }
        }
        3 => p.assign(4, (-300i32) as u32)?,
        4 => {
            require(personal && p.draft(6)? == 1, Fault::Denied)?;
            p.assign(7, 0)?;
            p.assign(4, 500)?;
        }
        5 => {
            require(personal && p.draft(6)? == 1, Fault::Denied)?;
            p.assign(8, 1)?;
        }
        6 => p.assign(4, 0)?,
        _ => return Err(Fault::Invalid),
    }
    Ok(())
}

fn legacy(p: &mut Page, kind: u32) -> Check {
    match kind {
        1 => p.assign(5, 1000),
        2..=4 => p.assign(5, (-3000i32) as u32),
        5 => Ok(()),
        6 => p.assign(5, 0),
        _ => Err(Fault::Invalid),
    }
}

fn display(total: i32) -> i32 {
    if total.unsigned_abs() <= 10000 {
        total
    } else if total < 0 {
        -10000
    } else {
        10000
    }
}

fn opinion(p: &mut Page, n: u32) -> Check {
    require(p.input(2)? != p.input(3)?, Fault::Denied)?;
    let stable = p.input(6)? as i32;
    require(stable.unsigned_abs() <= 10000, Fault::Range)?;
    p.emit([0; 8])?;
    for j in 0..n {
        let k = HEAD + ROW * j;
        require(p.input(k)? == j + 1, Fault::Conflict)?;
        require(p.input(k + 1)? >= p.draft(2)?, Fault::Time)?;
        for offset in 2..6 {
            require(p.input(k + offset)? == p.input(offset)?, Fault::Denied)?;
        }
        let old = p.draft(4)? as i32;
        let kind = p.input(k + 6)?;
        revise(p, kind)?;
        legacy(p, kind)?;
        p.assign(2, p.input(k + 1)?)?;
        p.assign(3, kind)?;
        p.assign(9, (p.draft(4)? as i32 - old) as u32)?;
    }
    if p.input(1)? == 0 || (p.len() - HEAD) / ROW != n {
        p.assign(9, 0)?;
    }
    for i in 4..6 {
        let total = stable + p.draft(i)? as i32;
        let shown = display(total);
        p.emit([total as u32, shown as u32, (shown > -3000) as u32])?;
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    let n = prefix(p)?;
    match p.input(0)? {
        0 => finance(p, n),
        1 => opinion(p, n),
        _ => Err(Fault::Unknown),
    }
}
