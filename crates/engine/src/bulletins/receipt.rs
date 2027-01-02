//! Structural verification only. The host never selects an event, speaker,
//! listener or offer and never completes a damaged reply.
use super::*;

fn check(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(BAD) }
}
fn zeros(words: &[u32]) -> Result<()> {
    check(words.iter().all(|&w| w == 0))
}
fn person(words: &[u32], ordinal: u32) -> Result<&[u32]> {
    check((1..=100).contains(&ordinal))?;
    let k = HEAD + ROW * (ordinal as usize - 1);
    Ok(&words[k..k + ROW])
}

fn origin(q: &[u32], p: &[u32]) -> Result<()> {
    if p[6] == 0 {
        return zeros(&p[6..14]);
    }
    let buyer = person(q, p[6])?;
    person(q, p[7])?;
    check(p[6] != p[7] && p[13] <= 10000)?;
    if p[1] == 0 {
        check(p[12] == p[6] && p[8] == p[2] + 14401)?;
        check(buyer[9] == 1 && buyer[7] != 0 && buyer[10] != 0)?;
        check(p[7] == buyer[8] && p[9] == buyer[6])?;
        check(p[10] == buyer[7] && p[11] == buyer[6])
    } else {
        check((1..=q[5]).contains(&p[12]))?;
        let k = 6 + (p[12] as usize - 1) * 8;
        check(p[6..8] == q[k..k + 2] && p[8..13] == q[k + 3..k + 8])
    }
}

fn appointment(p: &[u32], before: &[u32], r: &[u32], ordinal: u32) -> Result<()> {
    check(r[1] <= 100 && r[0] == before[0])?;
    let cap = if p[1] == 0 { p[4] } else { 100000 };
    check(r[4] == before[13].min(cap))?;
    if r[1] == 0 {
        return zeros(&r[2..4]);
    }
    check(p[6] != 0 && p[7] != ordinal)?;
    check(r[2].checked_add(before[2]) == Some(p[14]))?;
    check(r[3].checked_sub(before[3]) == Some(p[14] + 15))?;
    check(r[2] >= before[4] && r[3] <= before[5].min(p[15]))?;
    if p[1] == 0 {
        check(r[2].checked_sub(before[3]).is_some_and(|x| x >= p[8]))
    } else {
        check(r[2] >= p[2] + 28800)
    }
}

fn assessment(r: &[u32]) -> Result<()> {
    check(r[11] <= r[4] && (-10000..=10000).contains(&(r[10] as i32)))?;
    check(r[9] <= 10000 && r[5] <= 3 && r[12] <= 6)?;
    if r[5] == 0 {
        zeros(&r[6..11])?;
    }
    Ok(())
}
fn opening_person(p: &[u32], r: &[u32], ordinal: u32) -> Result<()> {
    assessment(r)?;
    zeros(&r[12..])?;
    if ordinal == p[6] {
        check(r[1] <= 1 && r[5..10] == [1, 1, p[8], 0, 10000])
    } else {
        check(r[5] == 0)
    }
}

pub(super) fn open(q: &[u32], p: Vec<u32>) -> Result<Circuit> {
    check(p.len() == SIZE && p[0] == 1 && p[1..5] == q[1..5] && p[5] == 0)?;
    zeros(&p[16..HEAD])?;
    let (start, end) = if p[1] == 0 {
        (15600, 17220)
    } else {
        (29400, 34500)
    };
    check(p[14] == p[2] + start && p[15] == p[2] + end)?;
    origin(q, &p)?;
    let mut occupied = [false; 101];
    for (index, (before, r)) in rows(q).zip(rows(&p)).enumerate() {
        let ordinal = index as u32 + 1;
        appointment(&p, before, r, ordinal)?;
        opening_person(&p, r, ordinal)?;
        let seat = r[1] as usize;
        check(seat == 0 || !occupied[seat])?;
        occupied[seat] = true;
    }
    Ok(Circuit {
        frames: vec![p],
        windows: vec![],
    })
}

fn silence(q: &[u32], reason: u32, w: Window) -> Result<()> {
    if reason == 1 {
        return check(q[6] == 0);
    }
    let witness = person(q, q[6])?;
    if reason == 2 {
        return check(!w.open);
    }
    check(w.open)?;
    if reason == 3 {
        return check(w.seconds < 2);
    }
    check(w.seconds >= 2)?;
    let missing = witness[1] == 0 || (q[5] != 0 && !rows(q).any(|r| r[5] == 2));
    match reason {
        4 => check(missing),
        5 => check(!missing && q[13] < w.minimum_interest),
        _ => Err(BAD),
    }
}

fn header(q: &[u32], p: &[u32], w: Window) -> Result<()> {
    check(p.len() == SIZE && p[..5] == q[..5] && p[6..16] == q[6..16])?;
    check(p[5] == q[5] + 1 && p[17] == q[14] + q[5] * 5 + 2)?;
    zeros(&p[27..HEAD])?;
    if p[18] != 0 {
        check(p[16] == 0)?;
        silence(q, p[18], w)?;
        return zeros(&p[19..27]);
    }
    let author = person(q, p[16])?;
    check(w.open && w.seconds >= 2 && w.minimum_interest <= p[13])?;
    check(author[1] > 0 && author[6] == p[19])?;
    if p[5] == 2 {
        check(author[5] == 2)
    } else {
        check(p[16] == p[6] && author[5] == 1)
    }
}
fn receipt(p: &[u32], old: &[u32], r: &[u32]) -> Result<()> {
    check(r[7] == p[17] && r[8] == p[16] && r[9] > 0)?;
    if p[5] == 3 {
        check(old[5] == 2 && r[5..7] == [3, 3] && r[13] == old[6])
    } else {
        check(old[5] == 0 && r[5..7] == [2, 2] && r[13] == 0)
    }
}
fn channel(p: &[u32], old: &[u32], r: &[u32], w: Window) -> Result<()> {
    let author = person(p, p[16])?;
    check((r[12] == 0) == (r[1] == 0))?;
    check((r[12] == 1) == (r[0] == author[0]))?;
    let distance = author[1].abs_diff(r[1]);
    let reach = w.reach.min([0, 9, 1, 2][p[5] as usize]);
    if r[12] >= 4 {
        check(distance <= reach)?;
    }
    match r[12] {
        2 => check(distance > 2 * reach),
        3 => check(distance > reach && distance <= 2 * reach),
        4 => receipt(p, old, r),
        5 => check(p[5] < 3 && old[5] != 0),
        6 => check(p[5] == 3 && old[5] != 2),
        _ => Ok(()),
    }
}

fn recipients(q: &[u32], p: &[u32], w: Window) -> Result<()> {
    let mut totals = [0u32; 7];
    for (old, r) in rows(q).zip(rows(p)) {
        check(old[..5] == r[..5])?;
        assessment(r)?;
        if p[16] == 0 {
            check(r[12] == 0)?;
        } else {
            channel(p, old, r, w)?;
            totals[r[12] as usize] += 1;
        }
        if r[12] != 4 {
            check(old[5..12] == r[5..12] && old[13] == r[13])?;
        }
    }
    check(totals == p[20..27])
}
pub(super) fn advance(c: &Circuit, w: Window, p: Vec<u32>) -> Result<Circuit> {
    let q = c.current();
    header(q, &p, w)?;
    recipients(q, &p, w)?;
    let mut next = c.clone();
    next.frames.push(p);
    next.windows.push(w);
    Ok(next)
}
