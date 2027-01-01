//! HCE1 records the immutable key, profile and observed inputs only.
use super::*;
use crate::journal::checksum;

const MAGIC: &[u8; 8] = b"HCE1LE\r\n";
const FIRST: usize = 8 + 5 * 4;
pub(super) const LIMIT: usize = (1517 - 5) / COMMAND;

fn offer(w: &mut Command, s: Offer) {
    w[2..10].copy_from_slice(&[
        s.id, s.revision, s.place, s.price, s.opens, s.closes, s.stock, s.seller,
    ]);
}

fn order(w: &mut Command, o: Order) {
    offer(w, o.listing.offer);
    w[10..].copy_from_slice(&[
        o.listing.product,
        o.buyer.account.actor,
        o.buyer.account.cash,
        o.buyer.frozen,
        o.limit,
        o.urgency,
        o.travel,
        o.cost,
        o.policy as u32,
    ]);
}

fn status(value: Status) -> u32 {
    match value {
        Status::Applied => 1,
        Status::Stock => 2,
        Status::Funds => 3,
        Status::Closed => 4,
        Status::Denied => 5,
        Status::Stale => 6,
        Status::Obstructed => 7,
        Status::RefundFunds => 8,
    }
}

// Copy the exact ledger row and its order reference. Zero represents a row
// without a payment link. The receiving device decides whether to accept it.
pub(super) fn evidence(w: &mut Command, row: &Receipt, at: u32, since: u32) {
    let order = match row.entry {
        Entry::Pay(id) => id,
        _ => 0,
    };
    w[10..17].copy_from_slice(&[
        row.id,
        row.actor,
        row.at,
        order,
        status(row.status),
        at,
        since,
    ]);
}

pub(super) fn encode(at: u32, event: Signal<'_>) -> Result<Command> {
    let mut w = [0; COMMAND];
    w[0] = at;
    match event {
        Signal::Origin { low, high } => w[1..4].copy_from_slice(&[1, low, high]),
        Signal::Notice(s) => {
            w[1] = 2;
            offer(&mut w, s.offer);
            w[10] = s.product;
        }
        Signal::Bid(o) => {
            w[1] = 3;
            order(&mut w, o);
        }
        Signal::Payment { ledger, receipt } => {
            w[1] = 4;
            offer(&mut w, ledger.offer());
            let row = ledger.receipt(receipt).ok_or(Error::Shape)?;
            let since = match row.entry {
                Entry::Pay(id) => ledger.receipt(id).map_or(0, |r| r.at),
                _ => 0,
            };
            evidence(&mut w, row, ledger.at(), since);
        }
        Signal::Wait => w[1] = 5,
    }
    Ok(w)
}

fn decision(code: u32) -> Result<Decision> {
    Ok(match code {
        0 => Decision::Unknown,
        1 => Decision::Origin,
        2 => Decision::Advertised,
        3 => Decision::Closed,
        4 => Decision::NoDeal,
        5 => Decision::Agreed,
        6 => Decision::Realized,
        7 => Decision::Waiting,
        _ => return Err(BAD),
    })
}

fn observation(at: u32, price: u32) -> bool {
    matches!((at, price), (0, 0) | (1.., 1..=14))
}

fn envelope(w: &[u32; WORDS]) -> bool {
    let money = w[6] == 0 || (100..=1400).contains(&w[6]);
    money && w[7] <= 1400 && w[8] <= 10000 && w[17] <= 14 && w[18] <= 14
}

fn references(w: &[u32; WORDS]) -> bool {
    let sale = if w[11] == 0 {
        w[13..16] == [0; 3]
    } else {
        !w[13..16].contains(&0)
    };
    sale && w[11] <= w[9] && w[9] <= w[5] && observation(w[9], w[10]) && observation(w[11], w[12])
}

fn agreement(w: &[u32; WORDS]) -> bool {
    if w[16] != 5 {
        return w[19..] == [0; 8];
    }
    w[19] != 0
        && w[20] != 0
        && w[21] == w[2]
        && (1..=14).contains(&w[22])
        && w[23] < w[24]
        && w[25] != 0
        && w[26] != w[0]
}

impl Prices {
    pub(super) fn accept(&mut self, command: Command, reply: &[u32]) -> Result<()> {
        let w: [u32; WORDS] = reply.try_into().map_err(|_| BAD)?;
        if w[..5] != self.words[..5] || w[5] != command[0] {
            return Err(BAD);
        }
        if !envelope(&w) || !references(&w) || !agreement(&w) {
            return Err(BAD);
        }
        self.decision = decision(w[16])?;
        self.words = w;
        self.journal.push(command);
        Ok(())
    }
}

pub(super) fn pack(state: &Prices) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    for word in state.words[..5]
        .iter()
        .chain(state.journal.iter().flatten())
    {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

fn unpack<const N: usize>(bytes: &[u8]) -> Result<[u32; N]> {
    let (words, rest) = bytes.as_chunks::<4>();
    if !rest.is_empty() || words.len() != N {
        return Err(BAD);
    }
    Ok(std::array::from_fn(|i| u32::from_le_bytes(words[i])))
}

pub(super) fn parse(bytes: &[u8]) -> Result<(Prices, Vec<Command>)> {
    let (body, sum) = bytes
        .split_at_checked(bytes.len().saturating_sub(8))
        .ok_or(BAD)?;
    if !body.starts_with(MAGIC) || !(FIRST..=FIRST + LIMIT * COMMAND * 4).contains(&body.len()) {
        return Err(BAD);
    }
    if checksum(body).to_le_bytes() != sum {
        return Err(BAD);
    }
    let [actor, product, market, learning, minimum] = unpack(&body[8..FIRST])?;
    let state = Prices::new(
        Key {
            actor,
            product,
            market,
        },
        Rules { learning, minimum },
    );
    let commands = body[FIRST..]
        .chunks(COMMAND * 4)
        .map(unpack)
        .collect::<Result<_>>()?;
    Ok((state, commands))
}
