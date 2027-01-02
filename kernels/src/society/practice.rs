//! OFC-01. One resident, one serial workshop, one two-gesture repair method.
use crate::{Check, Fault, Page, require};

const EPISODES: u32 = 68;

// The 18-word continuation follows the opcode. Its first five words bind
// resident, branch, station, CAL-01 repair aptitude and tool issuance.
fn identity(p: &Page) -> Check {
    require(p.get(1) != u32::MAX && p.get(3) != u32::MAX, Fault::Invalid)?;
    require(p.get(4) <= 10000 && p.get(5) <= 1, Fault::Range)
}

fn enroll(p: &mut Page) -> Check {
    require(p.len() == 8, Fault::Invalid)?;
    identity(p)?;
    for i in 1..=6 {
        p.put(p.get(i))?;
    }
    p.emit([0; 10])?;
    p.emit([p.get(7), 0])
}

fn sequence(a: u32, b: u32) -> Check {
    require(
        (1..=255).contains(&a) && (1..=255).contains(&b),
        Fault::Range,
    )
}

fn learned(p: &Page) -> bool {
    p.get(8) == 4 && p.get(9) == 9
}

fn theory(p: &Page) -> Check {
    if p.get(7) == 0 {
        for i in 8..=16 {
            require(p.get(i) == 0, Fault::Invalid)?;
        }
        return require(p.get(18) == 0, Fault::Invalid);
    }
    require(p.get(7) <= EPISODES, Fault::Capacity)?;
    sequence(p.get(8), p.get(9))?;
    require(p.get(14) <= 10000, Fault::Range)?;
    credential(p)
}

// A changed sequence revokes the current grant (10), not the fact that
// the resident once completed an exercise correctly (11). No repair
// can predate every successful exercise.
fn credential(p: &Page) -> Check {
    if p.get(11) == 0 {
        return require(p.get(10) == 0 && p.get(16) == 0, Fault::Invalid);
    }
    require(p.get(15) > 0, Fault::Invalid)?;
    require(p.get(11) >= 20 && p.get(11) <= p.get(13), Fault::Time)?;
    if p.get(10) == 0 {
        return require(p.get(7) > 1, Fault::Invalid);
    }
    require(learned(p) && p.get(10) <= p.get(12), Fault::Invalid)?;
    require(
        (p.get(10) == p.get(12)) == (p.get(11) == p.get(13)),
        Fault::Invalid,
    )
}

fn state(p: &Page) -> Check {
    identity(p)?;
    theory(p)?;
    let work = p.get(16).checked_mul(300).ok_or(Fault::Range)?;
    let drill = p.get(15).checked_mul(20).ok_or(Fault::Range)?;
    require(work.checked_add(drill) == Some(p.get(18)), Fault::Invalid)?;
    require(p.get(18) <= p.get(13) && p.get(13) <= p.get(6), Fault::Time)?;
    if p.get(15) == 0 {
        require(
            p.get(10) | p.get(12) | p.get(13) | p.get(16) == 0,
            Fault::Invalid,
        )?;
        return require(p.get(7) == 0 || p.get(14) == 2000, Fault::Invalid);
    }
    let attempts = p.get(15).checked_add(p.get(16)).ok_or(Fault::Range)?;
    require(attempts <= p.get(12).min(p.get(17)), Fault::Invalid)?;
    if p.get(15) == 1 && work > 0 {
        require(p.get(11) <= p.get(13) - work, Fault::Time)?;
    }
    require(p.get(5) == 1, Fault::Invalid)
}

fn copy(p: &mut Page) -> Check {
    for i in 1..=18 {
        p.put(p.get(i))?;
    }
    Ok(())
}

// Only the current FUT-05 projection can attest a lesson. The original fact
// never restores a source, commitment or place forgotten by this resident.
fn lesson(p: &Page) -> Check {
    require(p.len() == 31, Fault::Invalid)?;
    state(p)?;
    require(p.get(19) >= p.get(6) && p.get(23) <= p.get(19), Fault::Time)?;
    require(
        p.get(20) == p.get(2) && p.get(21) == p.get(1),
        Fault::Denied,
    )?;
    require(p.get(22) <= EPISODES, Fault::Capacity)?;
    require(p.get(22) > p.get(7), Fault::Conflict)?;
    require(p.get(24) == 3 && p.get(25) == 22, Fault::Denied)?;
    require(p.get(26) == p.get(3) && p.get(27) == 1, Fault::Denied)?;
    require(
        p.get(28) != u32::MAX && p.get(28) != p.get(1),
        Fault::Denied,
    )?;
    sequence(p.get(29), p.get(30))
}

fn study(p: &mut Page) -> Check {
    lesson(p)?;
    copy(p)?;
    p.fill(5, p.get(19));
    p.fill(6, p.get(22));
    p.fill(7, p.get(29));
    p.fill(8, p.get(30));
    if p.get(8) != p.get(29) || p.get(9) != p.get(30) {
        p.fill(9, 0);
    }
    if p.get(7) == 0 {
        p.fill(13, 2000);
    }
    Ok(())
}

fn offer(p: &Page) -> Check {
    require(p.len() == 30, Fault::Invalid)?;
    state(p)?;
    require(p.get(19) <= 1 && p.get(23) <= 1, Fault::Invalid)?;
    require(p.get(20) >= p.get(6) && p.get(21) >= p.get(20), Fault::Time)?;
    require(
        p.get(24) >= p.get(17) && p.get(26) == p.get(3),
        Fault::Conflict,
    )?;
    require(p.get(25) >= p.get(13), Fault::Conflict)?;
    if p.get(0) == 2 {
        return require(p.get(28) | p.get(29) == 0, Fault::Invalid);
    }
    require(p.get(28) > p.get(12), Fault::Duplicate)?;
    require(p.get(29) <= 10000, Fault::Range)
}

fn obstacle(p: &Page, seconds: u32) -> u32 {
    if p.get(7) == 0 {
        return 1;
    }
    if p.get(19) == 1 && p.get(10) == 0 {
        return 2;
    }
    if p.get(20) < p.get(22).max(p.get(25)) {
        return 3;
    }
    if p.get(5) & p.get(23) == 0 {
        return 4;
    }
    if p.get(27) == 0 {
        return 5;
    }
    if p.get(21) - p.get(20) < seconds {
        return 6;
    }
    0
}

fn review(p: &mut Page) -> Check {
    offer(p)?;
    let seconds = if p.get(19) == 0 { 20 } else { 300 };
    let status = obstacle(p, seconds);
    let knowledge = u32::from(p.get(7) != 0) + u32::from(p.get(10) != 0);
    let hours = if p.get(12) == 0 {
        0
    } else {
        (p.get(20) - p.get(13)) / 3600
    };
    let dex = p.get(14).saturating_sub(hours);
    let precision = (3 * dex + p.get(4)) / 4;
    p.emit([
        p.get(1),
        p.get(2),
        p.get(3),
        p.get(20),
        p.get(19),
        p.get(24),
    ])?;
    p.emit([knowledge, status, dex, precision, seconds])
}

fn next(value: u32) -> Check<u32> {
    value.checked_add(1).ok_or(Fault::Range)
}

// Cost and feedback are incurred even on a mistake. Only a successful
// exercise grants the right to deliver. Same direct rate as MEN-07.
fn perform(p: &mut Page) -> Check {
    match p.output(7) {
        0 => (),
        3 | 6 => return Err(Fault::Time),
        5 => return Err(Fault::Missing),
        _ => return Err(Fault::Denied),
    }
    let end = p.get(20) + p.output(10);
    let before = p.output(8) as i32;
    let after = before + 1000 * (p.get(29) as i32 - before) / 10000;
    let correct = learned(p);
    copy(p)?;
    p.fill(16, end);
    if p.get(19) == 0 && correct {
        p.fill(20, p.get(28));
        p.fill(21, end);
    }
    p.fill(22, p.get(28));
    p.fill(23, end);
    p.fill(24, after as u32);
    let count = 15 + p.get(19);
    p.fill(10 + count, next(p.get(count))?);
    p.fill(27, next(p.get(24))?);
    p.fill(28, p.get(18) + p.output(10));
    p.emit([p.get(27) - 1, u32::from(correct)])
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() > 0, Fault::Invalid)?;
    match p.get(0) {
        0 => enroll(p),
        1 => study(p),
        2 => review(p),
        3 => {
            review(p)?;
            perform(p)
        }
        _ => Err(Fault::Unknown),
    }
}
