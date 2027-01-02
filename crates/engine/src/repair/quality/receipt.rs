//! Identity, chronology and balance checks on recorded HCS1 pages.
use super::*;
use crate::production::Worker;
use crate::repair::wire::Job;

fn check(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(BAD) }
}

fn resident(q: &[u32], i: u32) -> Result<&[u32]> {
    check((1..=100).contains(&i))?;
    let k = 12 + (i as usize - 1) * 15;
    q.get(k..k + 15).ok_or(BAD)
}

fn access(row: &[u32], day: u32) -> Result<()> {
    check(row[2] != u32::MAX && row[5] <= 900 && row[6] <= 900)?;
    check(row[7] <= day + 21600 && row[8] >= day + 24300)
}

fn bid(q: &[u32], buyer: &[u32], w: &[u32], n: usize) -> Result<Bid> {
    check(w[0] == q[6 + n] && w[1] == q[8 + n])?;
    let person = resident(q, w[0])?;
    check((6..=7).contains(&w[2]) && w[3] <= q[5])?;
    if w[1] == 0 {
        check(w[2..4] == [6, 0])?;
    } else {
        check(w[2..4] == [7, q[5]])?;
    }
    check(w[4] == buyer[13 + n] && w[5] <= 10000)?;
    check((-10000..=13100).contains(&(w[6] as i32)) && w[7] <= 1)?;
    if w[7] == 1 {
        check(q[3] > 0)?;
        access(person, q[1])?;
    }
    Ok(Bid {
        provider: person[0],
        completed: w[1],
        price: w[2],
        wait: w[3],
        trust: w[4] as i32,
        expected: w[5],
        score: w[6] as i32,
        available: w[7] == 1,
    })
}

fn choice(q: &[u32], w: &[u32]) -> Result<Choice> {
    let buyer = resident(q, w[3])?;
    access(buyer, q[1])?;
    check(!q[6..8].contains(&w[3]) && w[6] == q[4].min(buyer[1]))?;
    let bids = [bid(q, buyer, &w[10..18], 0)?, bid(q, buyer, &w[18..26], 1)?];
    let reason = match w[4] {
        1 => Reason::Budget,
        2 => Reason::Unavailable,
        3 => Reason::Price,
        4 => Reason::Trust,
        5 => Reason::Wait,
        _ => return Err(BAD),
    };
    let provider = if w[5] == 0 {
        check(w[7..10] == [0; 3] && w[4] <= 2)?;
        check((reason == Reason::Budget) == bids.iter().any(|b| b.available))?;
        check(!bids.iter().any(|b| b.available && b.price <= w[6]))?;
        None
    } else {
        Some(resident(q, w[5])?[0])
    };
    Ok(Choice {
        actor: buyer[0],
        budget: w[6],
        bids,
        provider,
        reason,
    })
}

fn job(q: &[u32], w: &[u32], c: Choice) -> Result<Job> {
    let buyer = resident(q, w[3])?;
    let seller = resident(q, w[5])?;
    let quote = c.bids.iter().find(|b| b.provider == seller[0]).ok_or(BAD)?;
    check(quote.available && quote.price <= c.budget)?;
    check(w[9] == q[1] + 22500 + quote.wait && w[9] >= q[10])?;
    check(buyer[1].checked_sub(quote.price) == Some(w[7]))?;
    check(seller[1].checked_add(quote.price) == Some(w[8]))?;
    let reset = w[27 + (w[3] as usize - 1) * 4 + 3];
    check(reset == 0)?;
    Ok(Job {
        day: q[1],
        index: 1,
        customer: Worker {
            id: buyer[0],
            cash: w[7],
        },
        provider: Worker {
            id: seller[0],
            cash: w[8],
        },
        price: quote.price,
        start: w[9],
        wait: quote.wait,
        before: wire::unpack(buyer[2])?,
        after: wire::unpack(reset)?,
    })
}

pub(super) struct Page {
    pub(super) choice: Option<Choice>,
    pub(super) job: Option<Job>,
    pub(super) failures: Vec<Failure>,
}

fn failure(q: &[u32], a: &[u32]) -> Result<Failure> {
    check(a[9] > 0 && a[9] < q[1] && a[9].is_multiple_of(DAY))?;
    check(q[6..8].contains(&a[10]) && a[11] > 0 && a[12] == 0)?;
    check(a[3] >= a[11])?;
    Ok(Failure {
        day: a[9],
        index: 1,
        customer: a[0],
        provider: resident(q, a[10])?[0],
        usage: a[3],
        durability: a[11],
    })
}

fn continuity(a: &[u32], r: &[u32], provider: bool) -> Result<()> {
    check(a[0] == r[0] && r[1] <= 1 && r[2] <= r[1])?;
    if provider || a[2] == u32::MAX {
        return check(r[1] == 0);
    }
    if a[9] == 0 {
        return check(r[1] == a[4] && r[2] == 0);
    }
    if a[12] > 0 {
        return check(r[1] == 1 && r[2] == 0);
    }
    check(r[2] == r[1])
}

impl Page {
    pub(super) fn read(q: &[u32], w: &[u32]) -> Result<Self> {
        check(q.len() == 1512 && w.len() == 427)?;
        check(q[0] == 0 && q[..3] == w[..3] && q[1] <= u32::MAX - DAY)?;
        check(q[5] <= 600 && q[6] != q[7])?;
        let mut page = Self {
            choice: None,
            job: None,
            failures: vec![],
        };
        if w[3] == 0 {
            check(w[4..26] == [0; 22])?;
        } else {
            let c = choice(q, w)?;
            if c.provider.is_some() {
                page.job = Some(job(q, w, c)?);
            }
            page.choice = Some(c);
        }
        page.owners(q, w)?;
        Ok(page)
    }

    fn owners(&mut self, q: &[u32], w: &[u32]) -> Result<()> {
        let mut requests = 0;
        for (n, r) in w[27..].as_chunks::<4>().0.iter().enumerate() {
            let i = n as u32 + 1;
            let a = resident(q, i)?;
            continuity(a, r, q[6..8].contains(&i))?;
            if r[2] == 1 {
                self.failures.push(failure(q, a)?);
            }
            if i == w[3] {
                check(r[1] == 1)?;
            }
            if i != w[3] || w[5] == 0 {
                check(a[3] == r[3])?;
            }
            requests += r[1];
        }
        check(requests == w[26])
    }
}

pub(super) fn assessment(q: &[u32], w: &[u32]) -> Result<[u32; 3]> {
    check(q.len() == 10 && w.len() == 13 && q == &w[..10])?;
    check(w[10] <= 10000 && w[11] == w[10] && (1..=3333).contains(&w[12]))?;
    Ok([w[10], w[11], w[12]])
}

pub(super) struct Session<'a> {
    pub guild: &'a mut Guild,
    pub round: &'a mut Round,
    pub inspection: &'a mut Inspection,
}

impl Guild {
    fn old_work(&self, actor: u32) -> Option<Work> {
        self.inspections
            .iter()
            .rev()
            .filter_map(|i| i.work)
            .find(|w| w.delivery.customer == actor)
    }

    fn earlier_failure(&self, d: Delivery) -> Option<Failure> {
        self.inspections
            .iter()
            .rev()
            .flat_map(|i| &i.failures)
            .find(|f| f.day == d.day && f.index == d.index && f.customer == d.customer)
            .copied()
    }

    fn last(&self, actor: u32, providers: [u32; 2], positions: [u32; 2]) -> Result<[u32; 4]> {
        let Some(work) = self.old_work(actor) else {
            return Ok([0; 4]);
        };
        let d = work.delivery;
        let slot = providers.iter().position(|&p| p == d.provider).ok_or(BAD)?;
        Ok([
            d.day,
            positions[slot],
            work.durability,
            self.earlier_failure(d).map_or(0, |f| f.usage),
        ])
    }
}

impl Session<'_> {
    fn header(&self, initial: &[u32], ids: [u32; 2]) -> Vec<u32> {
        let [a, b] = [initial[7], initial[8]];
        let [ca, cb] = ids.map(|p| {
            self.guild
                .history
                .iter()
                .flat_map(|r| &r.deliveries)
                .filter(|d| d.provider == p)
                .count() as u32
        });
        let c = self.inspection.conditions;
        vec![
            0,
            initial[1],
            initial[2],
            initial[3],
            c.budget,
            c.wait,
            a,
            b,
            ca,
            cb,
            initial[10],
            0,
        ]
    }

    pub(super) fn encode(&self, initial: &[u32]) -> Result<Vec<u32>> {
        check(
            initial.len() == 1212 && self.round.usage.len() == 100 && self.round.offers.len() == 2,
        )?;
        let [a, b] = [initial[7], initial[8]];
        let ids = [self.round.offers[0].provider, self.round.offers[1].provider];
        let mut q = self.header(initial, ids);
        for (r, u) in initial[12..]
            .as_chunks::<12>()
            .0
            .iter()
            .zip(&self.round.usage)
        {
            check(u.actor == r[0] && u.cash == r[1])?;
            q.extend([
                u.actor,
                u.cash,
                r[2],
                u.seconds,
                u.requested.into(),
                r[5],
                r[6],
                r[7],
                r[8],
            ]);
            q.extend(self.guild.last(u.actor, ids, [a, b])?);
            q.extend(ids.map(|id| {
                self.guild
                    .opinion(u.actor, id)
                    .map_or(0, |o| o.effect as u32)
            }));
        }
        Ok(q)
    }

    pub(super) fn resolve(&mut self, gpu: &LocalGpu, initial: &[u32], block: u32) -> Result<()> {
        let q = self.encode(initial)?;
        let w = gpu
            .resolve(Program::Quality, &q, block)
            .map_err(Error::Device)?;
        let page = Page::read(&q, &w)?;
        self.inspection.failures = page.failures;
        self.inspection.choice = page.choice;
        if let Some(job) = page.job {
            let work = self.perform(gpu, job, block)?;
            self.round.deliveries.push(work.delivery);
            self.inspection.work = Some(work);
        }
        self.round.demand = w[26];
        for (i, r) in w[27..].as_chunks::<4>().0.iter().enumerate() {
            self.round.usage[i].requested = r[1] == 1;
            self.guild.usage[i] = r[3];
        }
        Ok(())
    }

    fn rework(&self, d: Delivery) -> Result<Option<Failure>> {
        let rework = self
            .inspection
            .failures
            .iter()
            .find(|f| f.customer == d.customer)
            .copied()
            .or_else(|| {
                self.guild
                    .old_work(d.customer)
                    .and_then(|w| self.guild.earlier_failure(w.delivery))
            });
        check(rework.is_some() == self.guild.old_work(d.customer).is_some())?;
        Ok(rework)
    }

    fn perform(&mut self, gpu: &LocalGpu, job: Job, block: u32) -> Result<Work> {
        let choice = self.inspection.choice.ok_or(BAD)?;
        let expected = choice
            .bids
            .iter()
            .find(|b| b.provider == job.provider.id)
            .ok_or(BAD)?
            .expected;
        let material = self.inspection.conditions.material;
        let d = self.guild.complete(gpu, job, block)?;
        let q = [
            1,
            d.day,
            d.place,
            d.customer,
            d.provider,
            d.start,
            d.price,
            expected,
            d.precision,
            material,
        ];
        let w = gpu
            .resolve(Program::Quality, &q, block)
            .map_err(Error::Device)?;
        let [produced, observed, durability] = assessment(&q, &w)?;
        let rework = self.rework(d)?;
        Ok(Work {
            delivery: d,
            material,
            produced,
            observed,
            expected,
            durability,
            rework,
        })
    }
}
