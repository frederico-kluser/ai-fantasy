//! Canonical command journals. No caller-supplied derived balances on reopen.
use super::*;
use crate::journal::checksum;

pub(super) fn wide(w: &[u32], k: usize) -> u64 {
    u64::from(w[k]) | (u64::from(w[k + 1]) << 32)
}

pub(super) fn address(a: Address) -> [u32; 4] {
    [
        a.observer,
        a.evaluated,
        a.proposition as u32,
        (a.proposition >> 32) as u32,
    ]
}

fn agreement(a: Agreement) -> [u32; 15] {
    let t = a.terms();
    [
        t.creditor,
        t.debtor,
        t.account,
        t.good,
        t.quantity,
        t.amount,
        t.due,
        t.version,
        a.at(),
        a.origin() as u32,
        (a.origin() >> 32) as u32,
        a.proposal() as u32,
        (a.proposal() >> 32) as u32,
        a.acceptance() as u32,
        (a.acceptance() >> 32) as u32,
    ]
}

fn accounts(w: &mut [u32], pos: usize, ledger: &Ledger) -> Result<()> {
    w[pos] = ledger.at();
    for (j, actor) in [w[11], w[10], w[2]].into_iter().enumerate() {
        let balance = ledger.balance(actor).ok_or(Error::Shape)?;
        w[pos + 1 + j] = balance.account.cash;
        w[pos + 4 + j] = balance.frozen;
    }
    Ok(())
}

fn lot(o: Offer) -> [u32; 5] {
    [o.id, o.revision, o.seller, o.price, o.place]
}

pub(super) fn promise(a: Agreement, opening: Opening<'_>) -> Result<Vec<u32>> {
    let mut w = vec![0; HEAD];
    w[2] = opening.employer;
    w[10..25].copy_from_slice(&agreement(a));
    w[25..30].copy_from_slice(&lot(opening.ledger.offer()));
    accounts(&mut w, 3, opening.ledger)?;
    Ok(w)
}

pub(super) fn handoff(w: &mut [u32], d: Delivery) -> Result<()> {
    let v = d.ledger.voucher(d.order, d.collection)?;
    w[31] = w[32];
    w[32] = 1;
    accounts(w, 33, &d.ledger)?;
    w[40..45].copy_from_slice(&lot(v.offer()));
    evidence(w, v.order(), v.collection())
}

pub(super) fn evidence(w: &mut [u32], r: PickupReceipt, c: PickupReceipt) -> Result<()> {
    w[45..49].copy_from_slice(&[r.id, r.actor, r.at, u32::from(r.status == Status::Applied)]);
    if let Entry::Reserve {
        offer,
        revision,
        price,
        terms,
        ..
    } = r.entry
    {
        w[50..53].copy_from_slice(&[offer, revision, price]);
        if let Price::Credit { due } = terms {
            w[49] = 1;
            w[53] = u32::try_from(due).map_err(|_| Error::Shape)?;
        }
    }
    if let Some(claim) = r.claim {
        w[54] = match claim.stage {
            Stage::Taken => 4,
            Stage::Eaten => 5,
            Stage::Reserved => 1,
            Stage::Paid => 2,
            Stage::Blocked => 3,
            Stage::Expired => 6,
            Stage::Cancelled => 7,
        };
        w[55] = claim.amount;
    }
    w[56..60].copy_from_slice(&[c.id, c.actor, c.at, u32::from(c.status == Status::Applied)]);
    if let Entry::Collect(order) = c.entry {
        w[60] = order;
    }
    Ok(())
}

pub(super) fn command(c: Command) -> [u32; ROW] {
    let mut r = [0; ROW];
    r[..4].copy_from_slice(&[c.id, c.at, c.revision, c.actor]);
    match c.action {
        Action::Pay(amount) => r[4..6].copy_from_slice(&[1, amount]),
        Action::Decide { protected } => r[4..6].copy_from_slice(&[2, protected]),
        Action::Wage(amount) => r[4..6].copy_from_slice(&[3, amount]),
        Action::Extend(a) => {
            r[4] = 4;
            r[5..].copy_from_slice(&agreement(a));
        }
        Action::Review => r[4] = 5,
    }
    r
}

pub(super) fn append(old: &[u32], record: [u32; ROW]) -> Vec<u32> {
    let mut w = old.to_vec();
    w[1] = 1;
    w.extend(record);
    w
}

pub(super) fn pack(words: &[u32]) -> Vec<u8> {
    let mut bytes = b"HCF1".to_vec();
    bytes.extend(words.iter().flat_map(|w| w.to_le_bytes()));
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

fn shape(w: &[u32], mode: u32) -> Result<()> {
    if w[0] != mode || w[1] != 0 {
        return Err(BAD);
    }
    let padding = match mode {
        0 if w[30..32] == [0, 0] && w[32] == 0 => 33,
        0 if w[30..32] == [0, 0] && w[32] == 1 => 61,
        1 => 8,
        _ => return Err(BAD),
    };
    if w[padding..HEAD].iter().any(|&n| n != 0) {
        return Err(BAD);
    }
    let (rows, tail) = w[HEAD..].as_chunks::<ROW>();
    if !tail.is_empty() {
        return Err(BAD);
    }
    for r in rows {
        row(mode, r)?;
    }
    Ok(())
}

fn row(mode: u32, r: &[u32; ROW]) -> Result<()> {
    let used = match (mode, r[4]) {
        (0, 1..=3) => 6,
        (0, 4) => ROW,
        (0, 5) => 5,
        (1, _) => 7,
        _ => return Err(BAD),
    };
    if r[used..].iter().any(|&v| v != 0) {
        return Err(BAD);
    }
    Ok(())
}

pub(super) fn parse(bytes: &[u8], mode: u32) -> Result<Vec<u32>> {
    if !(12 + 4 * HEAD..=12 + 4 * (HEAD + ROW * LIMIT)).contains(&bytes.len()) {
        return Err(BAD);
    }
    let (body, hash) = bytes.split_last_chunk::<8>().ok_or(BAD)?;
    if checksum(body) != u64::from_le_bytes(*hash) {
        return Err(BAD);
    }
    let (raw, tail) = body.strip_prefix(b"HCF1").ok_or(BAD)?.as_chunks::<4>();
    if !tail.is_empty() {
        return Err(BAD);
    }
    let w: Vec<_> = raw.iter().copied().map(u32::from_le_bytes).collect();
    shape(&w, mode)?;
    Ok(w)
}
