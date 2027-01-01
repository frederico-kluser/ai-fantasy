//! HCP1 inputs. Offset 10 delimits the closed prefix and 11 carries its cut.
use super::*;
use crate::journal::checksum;

const MAX: usize = HEADER + 16 * 4 + OP * LIMIT;
const FULL: SocietyError = SocietyError::Refused(Refusal::Capacity);

pub(super) fn initial(s: Offer, people: &[Account]) -> Result<Vec<u32>> {
    if !(2..=16).contains(&people.len()) {
        return Err(FULL);
    }
    let mut w = vec![
        people.len() as u32,
        s.id,
        s.revision,
        s.place,
        s.price,
        s.opens,
        s.closes,
        s.stock,
        s.seller,
        0,
        0,
        0,
    ];
    for a in people {
        w.extend([a.actor, a.cash, a.hunger.points, a.hunger.remainder]);
    }
    w[10] = w.len() as u32;
    Ok(w)
}

fn narrow(n: u64) -> Result<u32> {
    u32::try_from(n).map_err(|_| SocietyError::Transport(Error::Shape))
}

fn reserve(row: &mut [u32; OP], p: &Permit, until: u32, terms: Terms) -> Result<()> {
    let proposal = p.proposal();
    let offer = proposal.offer;
    row[4] = 1;
    row[6] = until;
    if let Terms::Credit { due } = terms {
        row[7] = narrow(due)?;
        row[8] = 1;
    }
    row[9..].copy_from_slice(&[
        proposal.actor,
        proposal.objective,
        proposal.revision,
        offer.id,
        offer.revision,
        offer.price,
        offer.place,
        offer.method as u32,
        offer.opens,
        offer.closes,
        proposal.quote.finish,
    ]);
    Ok(())
}

fn report(grant: Resolution) -> Result<[u32; 9]> {
    let e = grant.event;
    Ok([
        grant.granted.into(),
        e.actor,
        (e.id >> 32) as u32,
        e.id as u32,
        e.phase,
        e.resource,
        e.priority,
        narrow(e.start)?,
        narrow(e.due)?,
    ])
}

fn command(at: u32, op: Operation<'_>) -> Result<[u32; OP]> {
    let mut r = [0; OP];
    r[..4].copy_from_slice(&[at, op.id, op.actor, op.revision]);
    match op.action {
        Action::Reserve {
            permit,
            until,
            terms,
        } => reserve(&mut r, permit, until, terms)?,
        Action::Pay(id) => r[4..6].copy_from_slice(&[2, id]),
        Action::Collect {
            order,
            grant,
            place,
            access,
        } => {
            r[4..8].copy_from_slice(&[3, order, place, access.into()]);
            r[8..17].copy_from_slice(&report(grant)?);
        }
        Action::Retry(id) => r[4..6].copy_from_slice(&[4, id]),
        Action::Cancel { order, authorized } => {
            r[4..7].copy_from_slice(&[5, order, authorized.into()])
        }
        Action::Eat(id) => r[4..6].copy_from_slice(&[6, id]),
        Action::Repay(id) => r[4..6].copy_from_slice(&[7, id]),
        Action::Send { to, amount } => r[4..7].copy_from_slice(&[8, to, amount]),
    }
    Ok(r)
}

pub(super) fn append(w: &[u32], at: u32, batch: &[Operation<'_>]) -> Result<Vec<u32>> {
    let used = (w.len() - HEADER - 4 * w[0] as usize) / OP;
    if batch.len() > LIMIT - used {
        return Err(FULL);
    }
    let mut words = w.to_vec();
    words[9] = at;
    for &op in batch {
        words.extend(command(at, op)?);
    }
    Ok(words)
}

pub(super) fn pack(words: &[u32]) -> Vec<u8> {
    let mut bytes = b"HCP1".to_vec();
    bytes.extend(words.iter().flat_map(|w| w.to_le_bytes()));
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

fn record(r: &[u32; OP]) -> Result<()> {
    let used = match r[4] {
        1 if r[5] == 0 && r[8] <= 1 => OP,
        2 | 4 | 6 | 7 => 6,
        3 if r[7] <= 1 && r[8] <= 1 => 17,
        5 if r[6] <= 1 => 7,
        8 => 7,
        _ => return Err(BAD),
    };
    if r[used..].iter().any(|&w| w != 0) {
        return Err(BAD);
    }
    Ok(())
}

fn frame(w: &[u32]) -> Result<()> {
    if !(2..=16).contains(&w[0]) || w[10] as usize != w.len() || w[9] != w[11] {
        return Err(BAD);
    }
    let (rows, tail) = w
        .get(HEADER + 4 * w[0] as usize..)
        .ok_or(BAD)?
        .as_chunks::<OP>();
    if rows.len() > LIMIT || !tail.is_empty() {
        return Err(BAD);
    }
    for r in rows {
        record(r)?;
    }
    Ok(())
}

pub(super) fn parse(bytes: &[u8]) -> Result<Vec<u32>> {
    if !(12 + 4 * HEADER..=12 + 4 * MAX).contains(&bytes.len()) {
        return Err(BAD);
    }
    let (body, tag) = bytes.split_last_chunk::<8>().ok_or(BAD)?;
    if checksum(body) != u64::from_le_bytes(*tag) {
        return Err(BAD);
    }
    let (raw, tail) = body.strip_prefix(b"HCP1").ok_or(BAD)?.as_chunks::<4>();
    if !tail.is_empty() {
        return Err(BAD);
    }
    let words: Vec<_> = raw.iter().copied().map(u32::from_le_bytes).collect();
    frame(&words)?;
    Ok(words)
}
