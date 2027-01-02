//! Reconcile already settled station imports with the preceding food report.
//! Capacity is a projection at the appointment, never a second service.
use super::*;
use crate::{
    households::Service,
    practice::{Activity, Review},
};

/// One private daily balance. Flows cover this day only. Stocks are closing
/// balances after all activity, in portions, input units and whole coins.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Account {
    /// Midnight starting the interval, in seconds.
    pub start: u32,
    /// Station after all shifts, exercises and deliveries.
    pub closed: Workshop,
    /// Outstanding household debt.
    pub debt: u64,
    /// Outstanding claims on household debt.
    pub rights: u64,
    /// Portions consumed.
    pub meals: u64,
    /// Portions discarded.
    pub lost: u64,
    /// Household portions outside custody and the station.
    pub food: u64,
    /// Paid portions still awaiting pickup.
    pub held: u64,
    /// Food deliveries, including successful retries.
    pub delivered: u64,
    /// Payments on new food sales, excluding debt collections.
    pub payments: u64,
    /// Principal actually recovered today.
    pub installments: u64,
    /// Portions produced in all shifts.
    pub produced: u64,
    /// Payroll for production.
    pub wages: u64,
    /// Inputs consumed by production, teaching and paid work together.
    pub inputs: u64,
    /// Combined closing money of residents only.
    pub cash: u64,
    /// Units consumed by the initial exercises.
    pub training: u32,
    /// Paid repairs, including rework.
    pub repairs: u32,
    /// Total transferred from customers to repairers today.
    pub service_income: u32,
    /// Both candidates' readiness in teaching order on an unused commercial day.
    /// They compete for one appointment. The teaching day has no such slot.
    pub idle: Option<[Review; 2]>,
}

fn check(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(BAD) }
}

fn payment(day: &Day, post: &Market, price: u32) -> Result<u64> {
    let people = post.schedule().people();
    check(people.len() == 100 && day.receipts.len() == 100)?;
    match post.services.as_slice() {
        [] => check(price == 0)?,
        [s] => {
            let cash = |id| {
                day.receipts
                    .iter()
                    .find(|r| r.book.actor == id)
                    .map(|r| r.cash)
                    .ok_or(BAD)
            };
            check(s.customer.id != s.provider.id && (6..=7).contains(&price))?;
            check(cash(s.customer.id)?.checked_sub(price) == Some(s.customer.cash))?;
            check(cash(s.provider.id)?.checked_add(price) == Some(s.provider.cash))?;
        }
        _ => return Err(BAD),
    }
    let held = people.iter().map(|p| u64::from(p.account.cash)).sum();
    check(day.receipts.iter().map(|r| u64::from(r.cash)).sum::<u64>() == held)?;
    Ok(held)
}

fn materials(day: &Day, closed: Workshop, training: u32, repairs: u32) -> Result<(u64, u64, u64)> {
    let work = day.work.iter().filter_map(|w| w.production);
    let produced = work.clone().map(|p| u64::from(p.produced)).sum();
    let wages = work.clone().map(|p| u64::from(p.paid)).sum::<u64>();
    let inputs = work.map(|p| u64::from(p.consumed)).sum::<u64>() + u64::from(training + repairs);
    check(closed.food == day.after.food && closed.cash == day.after.cash)?;
    check(day.after.revision.checked_add(training + repairs) == Some(closed.revision))?;
    check(u64::from(day.before.cash) == wages + u64::from(closed.cash))?;
    check(u64::from(day.before.inputs) == inputs + u64::from(closed.inputs))?;
    Ok((produced, wages, inputs))
}

impl Account {
    pub(super) fn summarize(
        day: &Day,
        post: &Market,
        training: u32,
        service_income: u32,
        idle: Option<[Review; 2]>,
    ) -> Result<Self> {
        let cash = payment(day, post, service_income)?;
        let repairs = post.services.len() as u32;
        check(training == 0 || (training == 2 && day.start == 0 && repairs == 0))?;
        check(idle.is_some() == (repairs == 0 && training == 0))?;
        let closed = post.schedule().station();
        let (produced, wages, inputs) = materials(day, closed, training, repairs)?;
        let [debt, rights, meals, lost, food, held, delivered, payments] = day.totals();
        let installments = day
            .receipts
            .iter()
            .map(|r| u64::from(r.quote.installment))
            .sum();
        Ok(Self {
            start: day.start,
            closed,
            debt,
            rights,
            meals,
            lost,
            food,
            held,
            delivered,
            payments,
            installments,
            produced,
            wages,
            inputs,
            cash,
            training,
            repairs,
            service_income,
            idle,
        })
    }
}

fn verify_delivery(day: &Day, d: Delivery, s: Service) -> Result<()> {
    check((d.customer, d.provider) == (s.customer.id, s.provider.id))?;
    check(d.balances == [s.customer.cash, s.provider.cash])?;
    check((d.day, d.place, d.index) == (day.start, day.after.food.place, 1))?;
    check(d.wait == 0 && d.start == s.started && day.start.checked_add(22500) == Some(d.start))?;
    check(d.start.checked_add(300) == Some(d.end) && u64::from(d.end) == s.workshop.closed_at)?;
    check((d.receipt.id, d.receipt.end, d.receipt.correct) == (d.start, d.end, true))?;
    check((d.receipt.activity, d.receipt.precision) == (Activity::Repair, d.precision))?;
    let owner = day
        .receipts
        .iter()
        .find(|r| r.book.actor == d.customer)
        .ok_or(BAD)?;
    check(owner.book.wear == Some(d.wear_before) && s.wear == Need::default())
}

fn price(day: &Day, report: &quality::Inspection, round: &Round, market: &Market) -> Result<u32> {
    check(report.day == day.start && round.day == day.start)?;
    check(report.conditions == Conditions::default())?;
    match (
        report.work,
        round.deliveries.as_slice(),
        market.services.as_slice(),
    ) {
        (None, [], []) if report.choice.is_none_or(|c| c.provider.is_none()) => Ok(0),
        (Some(work), [d], [s]) if work.delivery == *d && day.start > 0 => {
            verify_delivery(day, *d, *s)?;
            let choice = report.choice.ok_or(BAD)?;
            check((choice.actor, choice.provider) == (d.customer, Some(d.provider)))?;
            let bid = choice
                .bids
                .iter()
                .find(|b| b.provider == d.provider)
                .ok_or(BAD)?;
            check((bid.available, bid.price, bid.expected) == (true, d.price, work.expected))?;
            check(bid.wait == d.wait && work.material == report.conditions.material)?;
            Ok(d.price)
        }
        _ => Err(BAD),
    }
}

impl Guild {
    pub(super) fn drills(&self, food: &Market, start: u32) -> Result<Vec<(u32, u32, Workshop)>> {
        if start != 0 {
            return Ok(Vec::new());
        }
        let class = self.class.as_ref().ok_or(BAD)?;
        check(&class.before == food)?;
        let mut drills = Vec::new();
        for member in &class.members {
            let r = member.drill;
            check(r.correct && r.activity == Activity::Train && r.id == 1)?;
            let at = r.end.checked_sub(20).ok_or(BAD)?;
            drills.push((member.actor, at, member.drill_station));
        }
        Ok(drills)
    }

    pub(super) fn account(&self, gpu: &LocalGpu, day: &Day, block: u32) -> Result<Account> {
        let report = self.inspection().ok_or(BAD)?;
        let round = self.history().last().ok_or(BAD)?;
        let income = price(day, report, round, self.market())?;
        let training = if day.start == 0 { 2 } else { 0 };
        let idle = if day.start != 0 && report.work.is_none() {
            Some(self.capacity(gpu, block)?)
        } else {
            None
        };
        Account::summarize(day, self.market(), training, income, idle)
    }

    /// Inspect each graduate for the last unused commercial appointment.
    /// Both reviews use the same station, with no booking or feedback.
    ///
    /// # Errors
    /// Rejects the teaching day, a paid delivery, different terms, a missing
    /// route or tool, incompatible calendars, or a device refusal.
    pub fn capacity(&self, gpu: &LocalGpu, block: u32) -> Result<[Review; 2]> {
        let report = self.inspection().ok_or(Error::Reference)?;
        if report.day == 0 || report.work.is_some() || report.conditions != Conditions::default() {
            return Err(Error::Reference);
        }
        let members = &self.class.as_ref().ok_or(BAD)?.members;
        let review = |m: &Member| {
            let offer = appointment(self.market(), m.actor, report.day)?;
            m.practice
                .inspect(gpu, self.market().schedule().station(), offer, block)
                .map_err(Error::Device)
        };
        Ok([review(&members[0])?, review(&members[1])?])
    }
}

pub(super) fn appointment(market: &Market, actor: u32, day: u32) -> Result<practice::Offer> {
    let schedule = market.schedule();
    let midnight = day.checked_add(DAY).ok_or(BAD)?;
    check(u64::from(midnight) == schedule.clock().now && market.services.is_empty())?;
    let p = schedule
        .people()
        .iter()
        .find(|p| p.account.id == actor)
        .ok_or(BAD)?;
    let [out, back] = schedule.costs(p.place).map_err(|_| BAD)?;
    check(out <= 900 && back <= 900)?;
    // The closing schedule carries tomorrow's identical interval.
    let free = p.calendar.free;
    check(
        free.from
            .checked_sub(DAY)
            .is_some_and(|start| start <= day + 21600),
    )?;
    check(
        free.until
            .checked_sub(DAY)
            .is_some_and(|end| end >= day + 24300),
    )?;
    check(
        market
            .books()
            .iter()
            .any(|b| b.actor == actor && b.wear.is_some()),
    )?;
    Ok(school::attempt(1, Activity::Repair, day + 22500, day + 22800).offer)
}
