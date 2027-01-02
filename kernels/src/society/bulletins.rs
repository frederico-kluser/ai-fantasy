//! VIV-05. A witnessed delivery, three possible turns and a private
//! assessment per resident. All person references use one-based positions.
use crate::{Check, Fault, Page, require};

const N: u32 = 100;
const HEAD: u32 = 40;
const ROW: u32 = 14;
const DAY: u32 = 86400;
const DIRECT: u32 = 1;
const HEARD: u32 = 2;
const AMENDED: u32 = 3;

fn row(i: u32) -> u32 {
    HEAD + (i - 1) * ROW
}

fn owner(i: u32) -> Check {
    require((1..=N).contains(&i), Fault::Missing)
}

// Route, absolute free interval, actual price, payment, counterpart,
// delivery, principal, worked seconds, tool ownership and present funds.
fn original(p: &Page, i: u32) -> Check {
    let k = row(i);
    let same = p.get(k + 1) == p.get(3);
    require(
        (p.get(k + 2) == 0) == same && (p.get(k + 3) == 0) == same,
        Fault::Conflict,
    )?;
    require(p.get(k + 4) <= p.get(k + 5), Fault::Time)?;
    let price = p.get(k + 6);
    let paid = p.get(k + 7);
    require(paid <= price && price <= 14, Fault::Range)?;
    require(p.get(k + 8) <= N && p.get(k + 8) != i, Fault::Conflict)?;
    require(p.get(k + 9) <= 1 && p.get(k + 10) <= 4, Fault::Range)?;
    require(p.get(k + 11) <= 10800 && p.get(k + 12) <= 1, Fault::Range)?;
    if p.get(k + 9) == 1 && price > 0 {
        require(
            p.get(k + 8) > 0 && price - paid == p.get(k + 10),
            Fault::Conflict,
        )?;
    }
    Ok(())
}

// A public claim about a real sale. Keep the first financed delivery with
// a cash deposit, never an announcement, a denied trip or a later pickup.
fn sale(p: &mut Page, i: u32) {
    let k = row(i);
    if p.output(6) != 0 || p.get(k + 9) == 0 || p.get(k + 7) == 0 || p.get(k + 10) == 0 {
        return;
    }
    p.fill(6, i);
    p.fill(7, p.get(k + 8));
    p.fill(8, p.get(2) + 14401);
    p.fill(9, p.get(k + 6));
    p.fill(10, p.get(k + 7));
    p.fill(11, p.get(k + 6));
    p.fill(12, i);
    p.fill(13, 8000);
}

// Repair observations are attested by the service coordinator in delivery
// order. Only the customer observed both the result and their expectation.
fn service(p: &mut Page, j: u32) -> Check {
    let k = 6 + 8 * j;
    let buyer = p.get(k);
    let provider = p.get(k + 1);
    owner(buyer)?;
    owner(provider)?;
    require(buyer != provider && p.get(k + 7) == j + 1, Fault::Conflict)?;
    let begin = p.get(k + 2);
    let end = p.get(k + 3);
    require(
        begin >= p.get(2) + 21600 && end <= p.get(2) + 28800,
        Fault::Time,
    )?;
    require(begin.checked_add(300) == Some(end), Fault::Time)?;
    require(j == 0 || begin >= p.get(k - 5), Fault::Time)?;
    require(p.get(k + 4) > 0, Fault::Range)?;
    require(p.get(k + 5) <= 10000 && p.get(k + 6) <= 10000, Fault::Range)?;
    // The biggest gap between outcome and expectation prompts the report.
    // Earlier service wins equal scores, independent of identities.
    let interest = 5000 + p.get(k + 5).abs_diff(p.get(k + 6)) / 2;
    if interest > p.output(13) {
        p.fill(6, buyer);
        p.fill(7, provider);
        p.fill(8, end);
        p.fill(9, p.get(k + 4));
        p.fill(10, p.get(k + 5));
        p.fill(11, p.get(k + 6));
        p.fill(12, j + 1);
        p.fill(13, interest);
    }
    Ok(())
}

// Offer limits use only this person's budget and knowledge. Uninformed
// listeners never read a hidden price, counterpart or service rating.
fn judge(p: &mut Page, k: u32) {
    let version = p.output(k + 5);
    let budget = p.output(k + 4);
    let evidence = p.output(k + 9) as i32;
    let mut effect = 0;
    let mut ceiling = budget;
    if version != 0 && p.get(1) == 0 {
        if version == HEARD {
            effect = -(evidence / 4);
            ceiling = budget.min(p.output(10));
        } else {
            ceiling = budget.min(p.output(9));
        }
    } else if version != 0 {
        let expected = if version == HEARD {
            5000
        } else {
            p.output(11) as i32
        };
        effect = (p.output(10) as i32 - expected) * evidence / 10000;
        ceiling = budget * (7500 + effect / 4) as u32 / 10000;
    } else if p.get(1) == 1 {
        ceiling = budget * 7500 / 10000;
    }
    p.fill(k + 10, effect as u32);
    p.fill(k + 11, ceiling);
}

// A voluntary second trip from home. The first meeting follows the
// commercial return. The repair shift includes the return by 08:00.
fn seat(p: &mut Page, i: u32, rank: u32) -> u32 {
    let k = row(i);
    let start = p.output(14);
    let mut from = p.get(2) + 28800;
    if p.get(1) == 0 {
        let at = p.get(2) + 14401;
        from = at.saturating_add(p.get(k + 3));
    }
    from = from.max(p.get(k + 4));
    let until = p.output(15).min(p.get(k + 5));
    if from > start || p.get(k + 2) > start - from {
        return rank;
    }
    if until < start + 15 || p.get(k + 3) > until - (start + 15) {
        return rank;
    }
    p.fill(k + 1, rank);
    p.fill(k + 2, start - p.get(k + 2));
    p.fill(k + 3, start + 15 + p.get(k + 3));
    rank + 1
}

// Queue by actual use of a tool today and then by stable ID. The subject
// cannot corroborate their own reputation. The witness keeps a private copy
// even when they cannot return to the meeting.
fn enroll(p: &mut Page, witness: u32) {
    let k = row(witness);
    p.fill(k + 5, DIRECT);
    p.fill(k + 6, 1);
    p.fill(k + 7, p.output(8));
    p.fill(k + 9, 10000);
    let mut rank = seat(p, witness, 1);
    for class in 0..2 {
        for i in 1..=N {
            let r = row(i);
            let priority = p.get(r + 11) > 0 && p.get(r + 12) != 0;
            if i != witness && i != p.output(7) && priority == (class == 0) {
                rank = seat(p, i, rank);
            }
        }
    }
}

fn open(p: &mut Page) -> Check {
    require(p.get(5) <= 2, Fault::Capacity)?;
    require(p.get(1) == 1 || p.get(5) == 0, Fault::Conflict)?;
    for i in 0..5 {
        p.fill(i, p.get(i));
    }
    p.fill(0, 1);
    let repair = p.get(1) == 1;
    p.fill(14, p.get(2) + if repair { 29400 } else { 15600 });
    p.fill(15, p.get(2) + if repair { 34500 } else { 17220 });
    for j in 0..p.get(5) {
        service(p, j)?;
    }
    for i in 1..=N {
        original(p, i)?;
        let k = row(i);
        p.fill(k, p.get(k));
        let cap = if repair { 100000 } else { p.get(4) };
        p.fill(k + 4, p.get(k + 13).min(cap));
        if !repair {
            sale(p, i);
        }
    }
    if p.output(6) != 0 {
        enroll(p, p.output(6));
    }
    for i in 1..=N {
        judge(p, row(i));
    }
    Ok(())
}

fn memory(p: &Page, i: u32) -> Check {
    let k = row(i);
    let v = p.get(k + 5);
    require(p.get(k + 1) <= N && p.get(k + 4) <= 100000, Fault::Range)?;
    require(v <= AMENDED && p.get(k + 9) <= 10000, Fault::Range)?;
    require((v == DIRECT) == (i == p.get(6)), Fault::Conflict)?;
    require(p.get(k + 7) <= p.get(14) + 15, Fault::Time)?;
    if v >= HEARD {
        require(p.get(k + 1) > 0 && p.get(k + 6) == v, Fault::Conflict)?;
        owner(p.get(k + 8))?;
        require(
            p.get(k + 8) != i && p.get(k + 7) > p.get(8),
            Fault::Conflict,
        )?;
    }
    if v == 0 {
        for j in 6..=10 {
            require(p.get(k + j) == 0, Fault::Conflict)?;
        }
    }
    Ok(())
}

// Preserve the private cut, discard the last turn's acoustic diagnostics.
fn copy(p: &mut Page) -> Check {
    let stage = p.get(5);
    require(stage < 3, Fault::Capacity)?;
    require(p.get(6) <= N && p.get(7) <= N, Fault::Missing)?;
    require(p.get(10) <= 10000 && p.get(11) <= 10000, Fault::Range)?;
    require(
        p.get(14) == p.get(2) + if p.get(1) == 0 { 15600 } else { 29400 },
        Fault::Time,
    )?;
    require(p.get(32) <= 1 && p.get(33) <= 5, Fault::Range)?;
    require(p.get(34) <= 9 && p.get(35) <= 10000, Fault::Range)?;
    for j in 0..16 {
        p.fill(j, p.get(j));
    }
    p.fill(5, stage + 1);
    p.fill(17, p.get(14) + 5 * stage + 2);
    for i in 1..=N {
        memory(p, i)?;
        let k = row(i);
        for j in 0..12 {
            p.fill(k + j, p.get(k + j));
        }
        p.fill(k + 13, p.get(k + 13));
    }
    Ok(())
}

// Independent relay: only an attendee who heard the original may repeat it.
// A correction needs somebody who can identify the receipt being replaced.
fn speaker(p: &Page) -> u32 {
    let witness = p.get(6);
    if witness == 0 || p.get(row(witness) + 1) == 0 {
        return 0;
    }
    if p.get(5) == 0 {
        return witness;
    }
    let mut best = 0;
    let mut rank = N + 1;
    for i in 1..=N {
        let k = row(i);
        if p.get(k + 5) == HEARD && p.get(k + 1) < rank {
            best = i;
            rank = p.get(k + 1);
        }
    }
    if p.get(5) == 2 && best != 0 {
        witness
    } else {
        best
    }
}

// Distinguish a missing encounter, a short window, silence by intention,
// and lack of an available source. Never fabricate a fallback utterance.
fn refusal(p: &Page, author: u32) -> u32 {
    if p.get(6) == 0 {
        return 1;
    }
    if p.get(32) == 0 {
        return 2;
    }
    if p.get(33) < 2 {
        return 3;
    }
    if author == 0 {
        return 4;
    }
    if p.get(13) < p.get(35) {
        return 5;
    }
    0
}

fn hear(p: &mut Page, i: u32, author: u32) -> Check {
    let k = row(i);
    let place = p.get(k + 1);
    let dist = p.get(row(author) + 1).abs_diff(place);
    let limit = match p.get(5) {
        0 => 9,
        1 => 1,
        _ => 2,
    };
    let reach = p.get(34).min(limit);
    let result = if place == 0 {
        0
    } else if i == author {
        1
    } else if reach == 0 || dist > reach * 2 {
        2
    } else if dist > reach {
        3
    } else {
        receive(p, k, author)?
    };
    p.fill(k + 12, result);
    let total = 20 + result;
    p.fill(total, p.output(total) + 1);
    Ok(())
}

// A recognized origin counts once. Grouped echoes and undirected
// corrections cannot alter memory. Speech has a distinct receipt time.
fn receive(p: &mut Page, k: u32, author: u32) -> Check<u32> {
    let correction = p.get(5) == 2;
    let version = p.get(k + 5);
    if correction && version != HEARD {
        return Ok(6);
    }
    if !correction && version != 0 {
        return Ok(5);
    }
    let fidelity = if p.get(5) == 1 { 6400 } else { 8000 };
    // The reference village starts each source at credibility 6000.
    let weight = fidelity * (6500 + 6000 / 4) / 10000;
    let next = if correction { AMENDED } else { HEARD };
    p.fill(k + 5, next);
    p.fill(k + 6, next);
    p.fill(k + 7, p.output(17));
    p.fill(k + 8, author);
    p.fill(k + 9, weight);
    p.fill(k + 13, if correction { 2 } else { 0 });
    judge(p, k);
    Ok(4)
}

fn turn(p: &mut Page) -> Check {
    copy(p)?;
    let author = speaker(p);
    let reason = refusal(p, author);
    p.fill(18, reason);
    if reason == 0 {
        p.fill(16, author);
        p.fill(19, p.get(row(author) + 6));
        for i in 1..=N {
            hear(p, i, author)?;
        }
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() == HEAD + N * ROW, Fault::Invalid)?;
    require(
        p.get(1) <= 1 && p.get(2).is_multiple_of(DAY),
        Fault::Invalid,
    )?;
    require(p.get(2) <= u32::MAX - DAY, Fault::Time)?;
    require(p.get(3) > 0 && (1..=14).contains(&p.get(4)), Fault::Range)?;
    p.emit([0; HEAD as usize])?;
    for i in 1..=N {
        let k = row(i);
        require(i == 1 || p.get(k - ROW) < p.get(k), Fault::Duplicate)?;
        p.emit([0; ROW as usize])?;
    }
    match p.get(0) {
        0 => open(p),
        1 => turn(p),
        _ => Err(Fault::Unknown),
    }
}
