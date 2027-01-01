//! Receipt transport. Checking identities and conservation never generates a trade.
use super::*;

fn pair(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}

fn join(low: u32, high: u32) -> u64 {
    u64::from(low) | (u64::from(high) << 32)
}

fn accounts(mode: u32, shop: Workshop, buyer: Worker) -> Vec<u32> {
    let [lo, hi] = pair(shop.closed_at);
    vec![
        mode,
        shop.revision,
        lo,
        hi,
        shop.food.place,
        shop.food.portions,
        shop.inputs,
        shop.cash,
        buyer.id,
        buyer.cash,
    ]
}

impl Order<'_> {
    pub(super) fn request(self, shop: Workshop) -> Result<Call, Error> {
        let e = self.bid.event;
        if (e.phase, e.resource) != sale_slot(shop.food.place) || e.start > e.due {
            return Err(Error::Shape);
        }
        let (mode, due) = match self.terms {
            Terms::Cash => (0, 0),
            Terms::Credit { due } => (1, due),
        };
        let mut w = accounts(mode, shop, self.buyer);
        w.extend(pair(e.id));
        w.push(self.price);
        w.extend(pair(e.due));
        w.extend(pair(due));
        w.extend([
            self.revision,
            e.actor,
            self.bid.granted as u32,
            self.plan.actor(),
        ]);
        w.extend(pair(self.plan.at()));
        w.extend([self.plan.place(), self.plan.intent().tag()]);
        Call::new(Rule::Trade, &w)
    }
}

impl Trade {
    pub(super) fn payment(&self, now: u64) -> Result<Call, Error> {
        let s = self.sale;
        let mut w = accounts(2, self.workshop, self.buyer);
        w.extend(pair(s.event));
        w.push(s.price);
        w.extend(pair(now));
        w.extend(pair(s.due.unwrap_or(0)));
        w.extend([s.place, s.owner]);
        w.extend(pair(s.bought_at));
        w.extend(pair(s.last));
        w.push(s.debt);
        Call::new(Rule::Trade, &w)
    }

    pub(super) fn read(words: &[u32], previous: Option<Sale>) -> Result<Self, Error> {
        let row: &[u32; 17] = words.try_into().map_err(|_| Error::Reply)?;
        let now = join(row[2], row[3]);
        let due = join(row[13], row[14]);
        let (bought_at, consumed_at) = match (row[0], previous) {
            (0 | 1, None) => (now, None),
            (2, Some(s)) => (s.bought_at, s.consumed_at),
            _ => return Err(Error::Reply),
        };
        Ok(Self {
            workshop: Workshop {
                revision: row[1],
                closed_at: now,
                food: FoodSupply {
                    place: row[4],
                    portions: row[5],
                },
                inputs: row[6],
                cash: row[7],
            },
            buyer: Worker {
                id: row[8],
                cash: row[9],
            },
            sale: Sale {
                event: join(row[10], row[11]),
                owner: row[8],
                place: row[4],
                bought_at,
                last: now,
                price: row[12],
                due: (due != 0).then_some(due),
                debt: row[16],
                paid_at: (row[15] != 0).then_some(now),
                consumed_at,
            },
        })
    }
}

impl Sale {
    pub(super) fn meal(&self, person: &Resident) -> Result<Call, Error> {
        let mut w = vec![3];
        w.extend(pair(self.event));
        w.push(self.owner);
        w.extend(pair(self.last));
        w.extend([self.consumed_at.is_none() as u32, person.id()]);
        w.extend(pair(person.at()));
        let hunger = person.body().hunger;
        w.extend([hunger.points, hunger.remainder]);
        Call::new(Rule::Trade, &w)
    }
}

impl Meal {
    pub(super) fn read(words: &[u32], sale: Sale, person: &Resident) -> Result<Self, Error> {
        let &[3, _, _, _, lo, hi, 0, points, remainder] = words else {
            return Err(Error::Reply);
        };
        let last = join(lo, hi);
        Ok(Self {
            sale: Sale {
                last,
                consumed_at: Some(last),
                ..sale
            },
            resident: person.with_hunger(Need { points, remainder }),
        })
    }
}

fn references(x: &[u32; 17], tail: &[u32]) -> bool {
    match (x[0], tail) {
        (0 | 1, &[rev, actor, 1, owner, lo, hi, place, 4]) => {
            (rev, actor, owner, place) == (x[1], x[8], x[8], x[4]) && [lo, hi] == x[13..15]
        }
        (2, &[place, owner, a, b, c, d, debt]) => {
            (place, owner, debt) == (x[4], x[8], x[12])
                && join(a, b) <= join(x[2], x[3])
                && join(a, b) < join(x[15], x[16])
                && join(a, b) <= join(c, d)
                && join(c, d) <= join(x[13], x[14])
        }
        _ => false,
    }
}

fn dated(x: &[u32; 17]) -> bool {
    let at = join(x[13], x[14]);
    let due = join(x[15], x[16]);
    let terms = match x[0] {
        0 => due == 0,
        1 => due > at,
        2 => due != 0,
        _ => false,
    };
    terms && join(x[2], x[3]) < at
}

fn balanced(x: &[u32; 17], y: &[u32; 17]) -> bool {
    let paid = y[15];
    let debt = y[16];
    x[12] > 0
        && paid.checked_add(debt) == Some(x[12])
        && (if x[0] == 1 { paid == 0 } else { debt == 0 })
        && x[7].checked_add(paid) == Some(y[7])
        && y[9].checked_add(paid) == Some(x[9])
        && y[5].checked_add((x[0] != 2) as u32) == Some(x[5])
}

fn transfer(x: &[u32; 17], y: &[u32; 17]) -> bool {
    x[0] == y[0]
        && x[1].checked_add(1) == Some(y[1])
        && x[13..15] == y[2..4]
        && (x[4], x[6], x[8]) == (y[4], y[6], y[8])
        && x[10..13] == y[10..13]
        && x[15..17] == y[13..15]
        && balanced(x, y)
}

fn need(points: u32, rem: u32) -> bool {
    rem < 3600 && (points < 10000 || (points == 10000 && rem == 0))
}

fn hunger(x: &[u32; 12], y: &[u32; 9]) -> bool {
    need(x[10], x[11]) && need(y[7], y[8]) && (y[7..] == [0, 0] || (y[7] < x[10] && y[8] == x[11]))
}

fn consumed(x: &[u32; 12], y: &[u32; 9]) -> bool {
    x[..4] == y[..4]
        && x[6] == 1
        && x[7] == x[3]
        && y[6] == 0
        && x[8..10] == y[4..6]
        && join(x[4], x[5]) <= join(y[4], y[5])
        && hunger(x, y)
}

pub(crate) fn valid_reply(call: &Call, values: &[u32]) -> bool {
    let input = &call.fields[2..];
    if input.first() == Some(&4) {
        return credit::valid(input, values);
    }
    if input.first() == Some(&3) {
        let (Ok(x), Ok(y)) = (input.try_into(), values.try_into()) else {
            return false;
        };
        return consumed(x, y);
    }
    let (Some((x, tail)), Ok(y)) = (input.split_first_chunk(), values.try_into()) else {
        return false;
    };
    dated(x) && references(x, tail) && transfer(x, y)
}
