//! Device order is authoritative. Decode whole receipts and retain the
//! corresponding immutable input records, without sorting them on the host.
use super::*;

fn status(tag: u32) -> Result<Status> {
    Ok(match tag {
        1 => Status::Applied,
        2 => Status::Stock,
        3 => Status::Funds,
        4 => Status::Closed,
        5 => Status::Denied,
        6 => Status::Stale,
        7 => Status::Obstructed,
        8 => Status::RefundFunds,
        _ => return Err(BAD),
    })
}

fn stage(tag: u32) -> Result<Stage> {
    Ok(match tag {
        1 => Stage::Reserved,
        2 => Stage::Paid,
        3 => Stage::Blocked,
        4 => Stage::Taken,
        5 => Stage::Eaten,
        6 => Stage::Expired,
        7 => Stage::Cancelled,
        _ => return Err(BAD),
    })
}

fn entry(r: &[u32; OP]) -> Result<Entry> {
    let order = r[5];
    Ok(match r[4] {
        1 => Entry::Reserve {
            objective: r[10],
            plan: r[11],
            offer: r[12],
            revision: r[13],
            price: r[14],
            until: r[6],
            terms: if r[8] == 0 {
                Terms::Cash
            } else {
                Terms::Credit { due: r[7].into() }
            },
        },
        2 => Entry::Pay(order),
        3 => Entry::Collect(order),
        4 => Entry::Retry(order),
        5 => Entry::Cancel(order),
        6 => Entry::Eat(order),
        7 => Entry::Repay(order),
        8 => Entry::Send {
            to: order,
            amount: r[6],
        },
        _ => return Err(BAD),
    })
}

fn event(actor: u32, r: &[u32; 7], state: Stage) -> Result<Option<Event>> {
    match (state, r[4], r[5]) {
        (Stage::Paid, 1.., due) if r[3].checked_add(1) == Some(due) => Ok(Some(Event {
            id: (u64::from(r[4]) << 32) | 0x8000_0000,
            actor,
            phase: 5,
            resource: 0,
            priority: 0,
            start: r[3].into(),
            due: due.into(),
        })),
        (Stage::Paid, _, _) => Err(BAD),
        (_, 0, 0) => Ok(None),
        _ => Err(BAD),
    }
}

fn receipt(w: &[u32], row: &[u32; OP], r: &[u32; 7]) -> Result<Receipt> {
    let status = status(r[1])?;
    let actor = row[2];
    let claim = if row[4] == 1 && status == Status::Applied {
        let stage = stage(r[2])?;
        if !(row[0]..=w[9]).contains(&r[3]) || r[6] > w[4] {
            return Err(BAD);
        }
        Some(Claim {
            stage,
            changed_at: r[3],
            amount: r[6],
            pending: event(actor, r, stage)?,
        })
    } else {
        if r[2..] != [0; 5] {
            return Err(BAD);
        }
        None
    };
    Ok(Receipt {
        id: row[1],
        actor,
        at: row[0],
        entry: entry(row)?,
        status,
        claim,
    })
}

fn balances(w: &[u32], reply: &[u32]) -> Result<Vec<Balance>> {
    let mut people = Vec::new();
    for (i, &[actor, cash, frozen, points, remainder]) in
        reply.as_chunks::<5>().0.iter().enumerate()
    {
        if actor != w[HEADER + i * 4] || frozen > cash || points > 10000 || remainder >= 3600 {
            return Err(BAD);
        }
        let account = Account {
            actor,
            cash,
            hunger: Need { points, remainder },
        };
        people.push(Balance { account, frozen });
    }
    Ok(people)
}

fn history(w: &[u32], rows: &[u32], words: &mut Vec<u32>) -> Result<Vec<Receipt>> {
    let first = words.len();
    let (records, tail) = rows.as_chunks::<7>();
    if !tail.is_empty() || w.len() != first + OP * records.len() {
        return Err(BAD);
    }
    let mut seen = [false; LIMIT];
    let mut list = Vec::new();
    for r in records {
        let offset = r[0] as usize;
        let relative = offset.checked_sub(first).ok_or(BAD)?;
        let used = seen.get_mut(relative / OP).ok_or(BAD)?;
        if !relative.is_multiple_of(OP) || *used {
            return Err(BAD);
        }
        *used = true;
        let (op, _) = w
            .get(offset..)
            .and_then(|s| s.split_first_chunk::<OP>())
            .ok_or(BAD)?;
        list.push(receipt(w, op, r)?);
        words.extend(op);
    }
    Ok(list)
}

pub(super) fn decode(w: &[u32], reply: &[u32]) -> Result<Ledger> {
    let (&[free, reserved, custody, carried, consumed], rest) =
        reply.split_first_chunk::<5>().ok_or(BAD)?;
    let lot = Lot {
        free,
        reserved,
        custody,
        carried,
        consumed,
    };
    let n = w[0] as usize;
    let (accounts, rows) = rest.split_at_checked(5 * n).ok_or(BAD)?;
    let balances = balances(w, accounts)?;
    let mut words = w[..HEADER + 4 * n].to_vec();
    let receipts = history(w, rows, &mut words)?;
    words[10] = words.len() as u32;
    words[11] = words[9];
    Ok(Ledger {
        words,
        lot,
        balances,
        receipts,
    })
}
