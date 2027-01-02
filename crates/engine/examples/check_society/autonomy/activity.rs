//! Additional monthly counts over the same audited transfers as CAL-02.
use super::*;
use hermeneutic_core::{
    households::Decision,
    repair::{
        Round,
        quality::{Inspection, Reason, Work},
    },
    resident::Need,
    shifts::Reason as Job,
    world_map::authored::Home,
};
use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct Food([u64; 7]);

impl Food {
    pub(crate) fn observe(&mut self, x: Decision) {
        let index = match x {
            Decision::Supplied => 0,
            Decision::Unavailable => 1,
            Decision::Retry => 2,
            Decision::Overdue => 3,
            Decision::Empty => 4,
            Decision::Refused => 5,
            Decision::Reserved => 6,
        };
        self.0[index] += 1;
    }
    pub(crate) fn reasons(&self) -> [u64; 7] {
        self.0
    }
    pub(crate) fn census(&self) -> u64 {
        self.0.iter().sum()
    }
    pub(crate) fn offers(&self) -> u64 {
        self.0[5] + self.0[6]
    }
}

pub(super) fn home(day: &Day, actor: u32) -> u32 {
    let receipt = day.receipts.iter().find(|r| r.book.actor == actor).unwrap();
    let Home::Existing(id) = receipt.quote.resident.home else {
        panic!("unknown home")
    };
    id
}

fn food(m: &Month, out: &mut String) {
    let mut counts = Food::default();
    let mut hungry = BTreeSet::new();
    let mut fasting = 0;
    for r in m.days().iter().flat_map(|d| &d.receipts) {
        counts.observe(r.quote.decision);
        fasting += u64::from(r.meals == 0);
        if r.hunger.points >= 1000 {
            hungry.insert(r.book.actor);
        }
    }
    assert_eq!(counts.census(), 3000);
    let reasons = counts.reasons();
    assert_eq!(reasons[2], 0);
    assert_eq!(
        reasons[6],
        m.accounts().iter().map(|a| a.delivered).sum::<u64>()
    );
    let mut data = [0; 10];
    data[0] = counts.offers();
    data[1..8].copy_from_slice(&reasons);
    data[8] = fasting;
    data[9] = hungry.len() as u64;
    row(
        out,
        "food",
        "offers supplied unavailable retry overdue empty refused reserved fasting hungry_people",
        data,
    );
}

fn jobs(m: &Month, out: &mut String) {
    let reasons = [
        Job::Closed,
        Job::Hungry,
        Job::Reserved,
        Job::Skill,
        Job::Busy,
        Job::Late,
        Job::Return,
        Job::Materials,
        Job::Funds,
        Job::Fixed,
        Job::Applied,
        Job::Worked,
        Job::Denied,
    ];
    let workers = m
        .days()
        .iter()
        .flat_map(|d| &d.work)
        .flat_map(|w| &w.decisions);
    let totals =
        reasons.map(|reason| workers.clone().filter(|d| d.reason == reason).count() as u64);
    assert_eq!(totals.iter().sum::<u64>(), 9000);
    row(
        out,
        "jobs",
        "closed hungry reserved skill busy late return_trip materials funds fixed applied worked denied",
        totals,
    );
}

#[derive(Default)]
struct Tools {
    owners: BTreeSet<u32>,
    used: BTreeSet<u32>,
    requests: BTreeSet<u32>,
    worn_days: u64,
    seconds: u64,
    offers: u64,
    absent: u64,
    expensive: u64,
    no_customer: u64,
}

impl Tools {
    fn account(&mut self, r: &Round, check: &Inspection) {
        assert_eq!(r.usage.len(), 100);
        for item in &r.usage {
            if item.wear.is_some() {
                self.owners.insert(item.actor);
            }
            if item.wear.is_some() && item.worked > 0 {
                self.used.insert(item.actor);
                self.worn_days += 1;
                self.seconds += u64::from(item.worked);
            }
            if item.requested {
                self.requests.insert(item.actor);
            }
        }
        let Some(c) = check.choice else {
            self.no_customer += u64::from(r.day > 0);
            return;
        };
        assert!(r.usage.iter().any(|u| u.actor == c.actor && u.requested));
        self.offers += c.bids.len() as u64;
        self.absent += u64::from(c.provider.is_none() && c.reason == Reason::Unavailable);
        self.expensive += u64::from(c.provider.is_none() && c.reason == Reason::Budget);
    }

    fn report(&self, m: &Month, out: &mut String) {
        let orders = m
            .accounts()
            .iter()
            .map(|a| u64::from(a.repairs))
            .sum::<u64>();
        let requests = m
            .guild()
            .history()
            .iter()
            .map(|r| u64::from(r.demand))
            .sum::<u64>();
        assert_eq!(self.owners.len(), 75);
        assert_eq!(self.offers, 2 * (orders + self.absent + self.expensive));
        assert_eq!(self.offers / 2 + self.no_customer, 29);
        row(
            out,
            "tools",
            "owners users use_days seconds requesters bids unavailable budget no_choice unserved",
            [
                self.owners.len() as u64,
                self.used.len() as u64,
                self.worn_days,
                self.seconds,
                self.requests.len() as u64,
                self.offers,
                self.absent,
                self.expensive,
                self.no_customer,
                requests - orders,
            ],
        );
    }
}

// The repair window changes only the payer's and recipient's cash and the
// payer's tool. Food and loan custody must pass through all 100 accounts.
fn transfers(day: &Day, closed: &Market, work: Option<Work>) {
    let after = closed.schedule().people();
    assert_eq!(after.len(), 100);
    assert_eq!(closed.books().len(), 100);
    for (r, b) in day.receipts.iter().zip(closed.books()) {
        let mut book = r.book;
        let mut cash = r.cash;
        if let Some(w) = work {
            let d = w.delivery;
            if book.actor == d.customer {
                assert_eq!(book.wear, Some(d.wear_before));
                book.wear = Some(Need::default());
                cash -= d.price;
                assert_eq!(cash, d.balances[0]);
            }
            if book.actor == d.provider {
                cash += d.price;
                assert_eq!(cash, d.balances[1]);
            }
        }
        assert!(*b == book);
        let person = after.iter().find(|p| p.account.id == b.actor).unwrap();
        assert_eq!(person.account.cash, cash);
        assert_eq!(person.calendar.hunger, r.hunger);
    }
}

fn closing(start: &Market, m: &Month, out: &mut String) {
    let a = m.accounts().last().unwrap();
    let day = m.days().last().unwrap();
    let station = start.schedule().station();
    let food = start.books().iter().map(|b| u64::from(b.food)).sum::<u64>()
        + u64::from(station.food.portions);
    let late = day
        .receipts
        .iter()
        .filter_map(|r| r.book.debt)
        .filter(|d| d.day < day.start)
        .map(|d| u64::from(d.amount))
        .sum();
    let paid = m.accounts().iter().map(|a| a.payments).sum();
    let installments = m.accounts().iter().map(|a| a.installments).sum();
    assert_eq!(food, 100);
    row(
        out,
        "closing",
        "initial food held debt rights late cash treasury inputs payments installments",
        [
            food,
            a.food + u64::from(a.closed.food.portions),
            a.held,
            a.debt,
            a.rights,
            late,
            a.cash,
            a.closed.cash.into(),
            a.closed.inputs.into(),
            paid,
            installments,
        ],
    );
}

fn continuity(m: &Month, out: &mut String) {
    let guild = m.guild();
    let deliveries = guild
        .inspections()
        .iter()
        .enumerate()
        .filter_map(|(n, i)| i.work.map(|w| (n, w.delivery)));
    let (n, d) = deliveries.clone().next().expect("no paid service");
    assert_eq!(n, 1, "the first delivery must be observed on day two");
    let home_id = home(&m.days()[n], d.customer);
    let (later, other) = deliveries
        .clone()
        .find(|(i, t)| *i > n && home(&m.days()[*i], t.customer) != home_id)
        .expect("no paid service in another home");
    row(
        out,
        "continuity",
        "first client home other_day other_client other_home",
        [
            n as u64 + 1,
            d.customer.into(),
            home_id.into(),
            later as u64 + 1,
            other.customer.into(),
            home(&m.days()[later], other.customer).into(),
        ],
    );
}

fn rework(m: &Month, out: &mut String) {
    let guild = m.guild();
    let (again, work) = guild
        .inspections()
        .iter()
        .enumerate()
        .find_map(|(i, s)| s.work.filter(|w| w.rework.is_some()).map(|w| (i, w)))
        .expect("no paid attempt following a new need");
    let d = work.delivery;
    let incident = work.rework.unwrap();
    let source = incident.day as usize / 86400;
    assert!(source < again);
    let first = guild.inspections()[source].work.unwrap().delivery;
    assert_eq!(
        (first.day, first.index, first.customer),
        (incident.day, incident.index, d.customer)
    );
    let item = guild.history()[again]
        .usage
        .iter()
        .find(|u| u.actor == d.customer)
        .unwrap();
    assert!(item.requested && item.seconds >= incident.usage);
    assert_eq!(guild.inspections()[again].choice.unwrap().actor, d.customer);
    row(
        out,
        "rework",
        "original_day client day usage durability paid",
        [
            source as u64 + 1,
            d.customer.into(),
            again as u64 + 1,
            incident.usage.into(),
            incident.durability.into(),
            d.price.into(),
        ],
    );
}

pub(super) fn audit_month(width: u32, start: &Market, end: &Month, out: &mut String) {
    let (t, distribution, delta) = audit::Report::default().read(width, CONFIRMATION, start, end);
    row(
        out,
        "activity",
        "people hungry shifts wages produced meals lost sales refused demand repairs income failures usage rework heard trust",
        t.flows.columns(),
    );
    row(out, "balances", "days delta", [t.balances, delta]);
    row(
        out,
        "participation",
        "workers worker_homes buyers buyer_homes clients client_homes providers earners highest",
        distribution,
    );
    food(end, out);
    jobs(end, out);
    let mut tools = Tools::default();
    for (n, day) in end.days().iter().enumerate() {
        let check = &end.guild().inspections()[n];
        transfers(day, end.closed(n).unwrap(), check.work);
        tools.account(&end.guild().history()[n], check);
    }
    tools.report(end, out);
    closing(start, end, out);
    continuity(end, out);
    rework(end, out);
}
