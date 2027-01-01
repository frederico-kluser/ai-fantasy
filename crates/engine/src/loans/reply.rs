//! Bind response indices and snapshots to the submitted records.
use super::*;

fn boolean(n: u32) -> Result<bool> {
    match n {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(BAD),
    }
}

fn frame(w: &mut Vec<u32>, r: &[u32]) -> Result<usize> {
    let (&[count, selected], _) = r.split_first_chunk::<2>().ok_or(BAD)?;
    let bytes = HEAD + ROW * count as usize;
    if count as usize > LIMIT || selected > count || bytes > w.len() {
        return Err(BAD);
    }
    match w[1] {
        0 if selected == 0 && bytes == w.len() => (),
        1 if selected > 0 && (w.len() == bytes || w.len() == bytes + ROW) => {
            if w[w.len() - ROW] != selected {
                return Err(BAD);
            }
            w.truncate(bytes);
            w[1] = 0;
        }
        _ => return Err(BAD),
    }
    Ok(selected as usize)
}

fn time(n: u32) -> Option<u32> {
    (n != 0).then_some(n)
}

fn state(r: &[u32]) -> Result<State> {
    let &[
        at,
        revision,
        due,
        debtor_cash,
        creditor_cash,
        payroll,
        debt,
        right,
        late,
        paid,
        delivery,
        overdue,
    ] = r
    else {
        return Err(BAD);
    };
    if debt != right || delivery > at || late > at || paid > at || due == 0 {
        return Err(BAD);
    }
    Ok(State {
        at,
        revision,
        due,
        debtor_cash,
        creditor_cash,
        payroll,
        debt,
        right,
        first_late: time(late),
        paid_at: time(paid),
        delivered_at: time(delivery),
        overdue: boolean(overdue)?,
    })
}

fn posting(r: &[u32; 13], cmd: &[u32; ROW]) -> Result<Receipt> {
    let outcome = match (cmd[4], r[0]) {
        (1, 1) => Outcome::Paid,
        (2, 2) => Outcome::Settled,
        (3, 3) => Outcome::Earned,
        (4, 4) => Outcome::Extended,
        (5, 5) => Outcome::Reviewed,
        (2, 6) => Outcome::Deferred,
        _ => return Err(BAD),
    };
    let state = state(&r[1..])?;
    if state.at != cmd[1] || Some(state.revision) != cmd[2].checked_add(1) {
        return Err(BAD);
    }
    Ok(Receipt {
        id: cmd[0],
        actor: cmd[3],
        outcome,
        state,
        amendment: (outcome == Outcome::Extended).then(|| wire::wide(cmd, 18)),
    })
}

pub(super) fn book(mut words: Vec<u32>, out: &[u32]) -> Result<(Contract, Option<Receipt>)> {
    let selected = frame(&mut words, out)?;
    let (head, data) = out.split_first_chunk::<14>().ok_or(BAD)?;
    let state = state(&head[2..])?;
    let (rows, tail) = data.as_chunks::<13>();
    if rows.len() != head[0] as usize || !tail.is_empty() {
        return Err(BAD);
    }
    let mut receipts = Vec::new();
    for (r, c) in rows.iter().zip(words[HEAD..].as_chunks::<ROW>().0) {
        receipts.push(posting(r, c)?);
    }
    if receipts.last().is_some_and(|r| r.state != state) {
        return Err(BAD);
    }
    let answer = selected.checked_sub(1).map(|i| receipts[i]);
    Ok((
        Contract {
            words,
            state,
            receipts,
        },
        answer,
    ))
}

fn rating(contribution: u32, row: &[u32]) -> Result<Evaluation> {
    let &[total, shown, tag] = row else {
        return Err(BAD);
    };
    let shown = shown as i32;
    if shown.unsigned_abs() > 10000 {
        return Err(BAD);
    }
    let answer = if boolean(tag)? {
        Act::Accept
    } else {
        Act::Refuse
    };
    Ok(Evaluation {
        contribution: contribution as i32,
        total: total as i32,
        shown,
        answer,
    })
}

pub(super) fn opinion(mut words: Vec<u32>, out: &[u32]) -> Result<(Opinion, i32)> {
    frame(&mut words, out)?;
    if out.len() != 16 || out[3] > 6 {
        return Err(BAD);
    }
    let state = Judgment {
        at: out[2],
        stable: words[6] as i32,
        revised: rating(out[4], &out[10..13])?,
        legacy: rating(out[5], &out[13..16])?,
        hurt: boolean(out[6])?,
        moral_debt: boolean(out[7])?,
        forgiven: boolean(out[8])?,
    };
    Ok((Opinion { words, state }, out[9] as i32))
}
