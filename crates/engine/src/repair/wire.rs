//! HCS1 repair framing. The reader checks identity, accounting and chronology.
//! It never schedules work, prices an offer, or chooses a customer.
use super::*;
use crate::{
    households::{Receipt, Service},
    practice::Activity,
    production::Worker,
    shifts::Schedule,
};

fn check(valid: bool) -> Result<()> {
    if valid { Ok(()) } else { Err(BAD) }
}

fn input(schedule: &Schedule, r: &Receipt, usage: u32) -> Result<[u32; 12]> {
    let q = r.quote;
    let actor = r.book.actor;
    let person = q.resident;
    let profile = schedule
        .profiles
        .iter()
        .find(|p| p.actor == actor)
        .ok_or(BAD)?;
    let [out, back] = schedule.costs(person.place).map_err(|_| BAD)?;
    let calendar = person.calendar;
    let pack = |n: Need| n.points * 3600 + n.remainder;
    check(profile.tool.is_some() == r.book.wear.is_some())?;
    Ok([
        actor,
        r.cash,
        r.book.wear.map_or(u32::MAX, pack),
        q.worked,
        usage,
        out,
        back,
        calendar.free.from,
        calendar.free.until,
        profile.repair,
        pack(calendar.hunger),
        r.meals,
    ])
}

impl Guild {
    pub(super) fn request(&self, day: &Day, policy: Policy) -> Result<Vec<u32>> {
        let schedule = self.market.schedule();
        let w = schedule.station();
        check(day.receipts.len() == 100 && w == day.after)?;
        check(u64::from(day.start) + u64::from(DAY) == schedule.clock().now)?;
        let mut words = vec![
            u32::from(self.class.is_some()),
            day.start,
            w.food.place,
            w.inputs,
            policy.stalls,
            policy.published,
            policy.alternative,
            0,
            0,
            day.terms.hours,
            w.closed_at.try_into().map_err(|_| BAD)?,
            0,
        ];
        if let Some(class) = &self.class {
            for (n, member) in class.members.iter().enumerate() {
                let i = day
                    .receipts
                    .iter()
                    .position(|r| r.book.actor == member.actor)
                    .ok_or(BAD)?;
                check(member.practice.credential().is_some())?;
                words[7 + n] = i as u32 + 1;
            }
        }
        for (r, used) in day.receipts.iter().zip(self.usage) {
            words.extend(input(schedule, r, used)?);
        }
        Ok(words)
    }

    pub(super) fn post(
        &mut self,
        gpu: &LocalGpu,
        day: &Day,
        policy: Policy,
        block: u32,
    ) -> Result<Round> {
        let request = self.request(day, policy)?;
        self.dispatch(gpu, &request, 8000, block)
    }

    pub(super) fn dispatch(
        &mut self,
        gpu: &LocalGpu,
        request: &[u32],
        feedback: u32,
        block: u32,
    ) -> Result<Round> {
        let reply = gpu
            .resolve(Program::Repair, request, block)
            .map_err(Error::Device)?;
        let mut plan = Plan::read(request, &reply)?;
        if let Some(enrollment) = plan.lesson {
            self.class = Some(enrollment.train(gpu, &mut self.market, feedback, block)?);
        }
        for job in plan.jobs {
            let delivery = self.complete(gpu, job, block)?;
            plan.round.deliveries.push(delivery);
        }
        self.usage = plan.usage;
        Ok(plan.round)
    }

    pub(super) fn complete(&mut self, gpu: &LocalGpu, job: Job, block: u32) -> Result<Delivery> {
        let class = self.class.as_mut().ok_or(BAD)?;
        let member = class
            .members
            .iter_mut()
            .find(|m| m.actor == job.provider.id)
            .ok_or(BAD)?;
        let mut workshop = self.market.schedule().station();
        let action = school::attempt(job.start, Activity::Repair, job.start, job.start + 300);
        let receipt = member
            .practice
            .execute(gpu, &mut workshop, action, block)
            .map_err(Error::Device)?;
        check(receipt.correct && receipt.end == job.start + 300)?;
        let service = Service {
            workshop,
            started: job.start,
            customer: job.customer,
            provider: job.provider,
            wear: job.after,
        };
        self.market = self.market.with_service(service).map_err(Error::Market)?;
        Ok(Delivery {
            day: job.day,
            index: job.index,
            customer: job.customer.id,
            provider: job.provider.id,
            place: workshop.food.place,
            start: job.start,
            end: receipt.end,
            wait: job.wait,
            balances: [job.customer.cash, job.provider.cash],
            price: job.price,
            wear_before: job.before,
            precision: receipt.precision,
            receipt,
        })
    }
}

pub(super) struct Job {
    pub(super) day: u32,
    pub(super) index: u32,
    pub(super) customer: Worker,
    pub(super) provider: Worker,
    pub(super) price: u32,
    pub(super) start: u32,
    pub(super) wait: u32,
    pub(super) before: Need,
    pub(super) after: Need,
}

struct Plan {
    round: Round,
    usage: [u32; 100],
    lesson: Option<school::Enrollment>,
    jobs: Vec<Job>,
}

fn row(request: &[u32], id: u32) -> Result<&[u32]> {
    check((1..=100).contains(&id))?;
    let start = id as usize * 12;
    request.get(start..start + 12).ok_or(BAD)
}

fn available(person: &[u32], day: u32) -> Result<()> {
    check(person[5] <= 900 && person[6] <= 900)?;
    check(person[7] <= day + 21600 && person[8] >= day + 24300)?;
    check(person[2] != u32::MAX)
}

fn school(request: &[u32], reply: &[u32]) -> Result<school::Enrollment> {
    check(request[1] == 0 && request[3] >= 2 && reply[7] == 0)?;
    check(reply[8] == 22500 && reply[9..41] == [0; 32])?;
    let actor = |i| {
        let person = row(request, i)?;
        available(person, 0)?;
        check(person[3] == 0)?;
        Ok(person[0])
    };
    let teacher = actor(reply[3])?;
    let students = [actor(reply[4])?, actor(reply[5])?];
    check(!students.contains(&teacher) && students[0] != students[1])?;
    Ok(school::Enrollment {
        teacher,
        students,
        place: reply[2],
        at: reply[8],
    })
}

fn offer(person: &[u32], index: usize, request: &[u32], w: &[u32]) -> Result<Offer> {
    let decision = match w[2] {
        0 => Decision::Closed,
        1 => Decision::Quiet,
        2 => Decision::Alternative,
        3 => Decision::Offered,
        4 => Decision::Away,
        5 => Decision::Empty,
        _ => return Err(BAD),
    };
    let made = decision == Decision::Offered;
    check(w[0] <= 14 && w[1] <= 1 && w[3] <= 2)?;
    check((decision == Decision::Closed) == (index >= request[4] as usize))?;
    check((w[1] == 1) == (made && index < request[5] as usize))?;
    check(w[4] == 300 * w[3] && w[5] == w[0] * w[3])?;
    if made {
        available(person, request[1])?;
        check(w[0] > request[6] && w[6] == 600 - w[4])?;
    } else {
        check(w[3..7] == [0; 4])?;
        check((decision == Decision::Alternative) == (w[0] > 0))?;
        check(w[0] <= request[6])?;
    }
    Ok(Offer {
        provider: person[0],
        decision,
        price: w[0],
        announced: w[1] == 1,
        clients: w[3],
        seconds: w[4],
        income: w[5],
        idle: w[6],
    })
}

pub(super) fn unpack(w: u32) -> Result<Need> {
    check(w <= 10000 * 3600)?;
    Ok(Need {
        points: w / 3600,
        remainder: w % 3600,
    })
}

impl Plan {
    fn read(request: &[u32], reply: &[u32]) -> Result<Self> {
        check(request.len() == 1212 && reply.len() == 441)?;
        check(request[..3] == reply[..3] && request[1].checked_add(DAY).is_some())?;
        let policy = Policy {
            stalls: request[4],
            published: request[5],
            alternative: request[6],
        };
        policy.validate()?;
        let round = Round {
            day: request[1],
            policy,
            usage: vec![],
            demand: reply[6],
            offers: vec![],
            deliveries: vec![],
        };
        let mut plan = Self {
            round,
            usage: [0; 100],
            lesson: None,
            jobs: vec![],
        };
        if request[0] == 0 {
            plan.lesson = Some(school(request, reply)?);
        } else {
            plan.trades(request, reply)?;
        }
        plan.tools(request, &reply[41..])?;
        Ok(plan)
    }

    fn tools(&mut self, request: &[u32], records: &[u32]) -> Result<()> {
        let mut needs = 0;
        for (i, w) in records.as_chunks::<4>().0.iter().enumerate() {
            let p = row(request, i as u32 + 1)?;
            check(w[0] == p[0] && w[2] <= 1)?;
            if p[2] == u32::MAX {
                check(w[1..] == [0; 3])?;
            } else {
                check(p[3].checked_add(p[4]) == Some(w[1]))?;
            }
            let repaired = self.jobs.iter().any(|j| j.customer.id == w[0]);
            if repaired {
                check(w[2] == 1 && w[3] == 0)?;
            } else {
                check(w[3] == w[1])?;
            }
            self.usage[i] = w[3];
            let wear = (p[2] != u32::MAX).then(|| unpack(p[2])).transpose()?;
            self.round.usage.push(Use {
                actor: w[0],
                worked: p[3],
                cash: p[1],
                wear,
                seconds: w[1],
                requested: w[2] == 1,
            });
            needs += w[2];
        }
        check(needs == self.round.demand)
    }

    fn trades(&mut self, request: &[u32], reply: &[u32]) -> Result<()> {
        check(request[0] == 1 && request[1] > 0 && reply[3] == 0 && reply[8] == 0)?;
        check(reply[4..6] == request[7..9] && reply[4] != reply[5])?;
        check(reply[7] <= request[3].min(2))?;
        for (i, w) in reply[9..23].as_chunks::<7>().0.iter().enumerate() {
            self.round
                .offers
                .push(offer(row(request, reply[4 + i])?, i, request, w)?);
        }
        for (i, w) in reply[23..41].as_chunks::<9>().0.iter().enumerate() {
            if i < reply[7] as usize {
                let job = self.job(request, w)?;
                self.jobs.push(job);
            } else {
                check(*w == [0; 9])?;
            }
        }
        for item in &self.round.offers {
            let assigned = self
                .jobs
                .iter()
                .filter(|j| j.provider.id == item.provider)
                .count();
            check(assigned == item.clients as usize)?;
        }
        Ok(())
    }

    fn running_balance(&self, buyer: &[u32], seller: &[u32], w: &[u32]) -> Result<u32> {
        let mut cash = seller[1];
        if let Some(first) = self.jobs.first() {
            check(first.customer.id != buyer[0] && first.start + 300 <= w[2])?;
            if first.provider.id == seller[0] {
                check(w[7] == 600)?;
                cash = first.provider.cash;
            } else {
                check(w[7] == 300)?;
            }
        } else {
            check(w[7] == 0)?;
        }
        Ok(cash)
    }

    fn job(&self, request: &[u32], w: &[u32]) -> Result<Job> {
        let buyer = row(request, w[0])?;
        let seller = row(request, w[1])?;
        let day = request[1];
        available(buyer, day)?;
        check(!request[7..9].contains(&w[0]))?;
        let item = self
            .round
            .offers
            .iter()
            .find(|o| o.provider == seller[0])
            .ok_or(BAD)?;
        check(item.announced && item.price == w[4])?;
        check(w[2].checked_sub(day + 22500) == Some(w[7]) && w[7] <= 600)?;
        check(w[2] + 300 == w[3] && w[2] as u64 >= u64::from(request[10]))?;
        let cash = self.running_balance(buyer, seller, w)?;
        check(buyer[1].checked_sub(w[4]) == Some(w[5]))?;
        check(cash.checked_add(w[4]) == Some(w[6]))?;
        check(w[8] == 0)?;
        Ok(Job {
            day,
            index: self.jobs.len() as u32 + 1,
            start: w[2],
            wait: w[7],
            price: w[4],
            customer: Worker {
                id: buyer[0],
                cash: w[5],
            },
            provider: Worker {
                id: seller[0],
                cash: w[6],
            },
            before: unpack(buyer[2])?,
            after: unpack(w[8])?,
        })
    }
}

pub(super) fn labels(
    gpu: &LocalGpu,
    actors: [u32; 2],
    rows: &[Round],
    minimum: u32,
    block: u32,
) -> Result<[Label; 2]> {
    if !(1..=30).contains(&rows.len()) || !(1..=60).contains(&minimum) {
        return Err(Error::Reference);
    }
    let batch = actors.map(|id| {
        let mut request = vec![2, id, minimum];
        request.extend(
            rows.iter()
                .flat_map(|day| day.deliveries.iter().map(|d| d.provider)),
        );
        request
    });
    let replies = gpu
        .society(Program::Repair, &batch, block)
        .map_err(|e| Error::Device(SocietyError::Transport(e)))?;
    check(replies.len() == 2)?;
    let read = |i: usize| {
        let row = replies[i]
            .as_ref()
            .map_err(|e| Error::Device(SocietyError::Refused(*e)))?;
        label(&batch[i], row)
    };
    Ok([read(0)?, read(1)?])
}

fn label(request: &[u32], row: &[u32]) -> Result<Label> {
    let &[provider, count, active] = row else {
        return Err(BAD);
    };
    check(provider == request[1] && active <= 1)?;
    check(request[3..].iter().filter(|&&p| p == provider).count() == count as usize)?;
    Ok(Label {
        provider,
        count,
        active: active == 1,
    })
}

#[cfg(test)]
mod tests;
