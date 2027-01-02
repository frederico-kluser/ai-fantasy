//! Measurements over confirmed receipts. Keep every denominator local to one village.
use super::*;
use hermeneutic_core::{
    households::{Decision, Response},
    repair::{month::Account, quality::Reason},
    world_map::authored::Home,
};
use indicators::{Flows, Participation, Totals};
use std::{collections::BTreeSet, fmt::Write};

const DAILY: &str = "daily,width,seed,day,people,hungry,shifts,workers,wages,produced,meals,lost,food,held,reserved,lots,sales,refused,payments,debt,rights,late,cash,treasury,inputs,demand,repairs,income,failures,usage,rework,heard,trust,delta";
const SUMMARY: &str = "summary,width,seed,people,hungry,shifts,wages,produced,meals,lost,sales,refused,demand,repairs,income,failures,usage,rework,heard,trust,workers,worker_homes,buyers,buyer_homes,clients,client_homes,providers,earners,highest,balances,delta,first,original,altered";
const CONTRAST: &str = "contrast,width,seed,home,people,missing,crisis_meals,control_meals,crisis_fasting,control_fasting,crisis_hunger,control_hunger";

/// Monthly evidence and the optional paired crisis comparison.
#[derive(Default)]
pub struct Report {
    days: Vec<String>,
    months: Vec<String>,
    pairs: Vec<String>,
}

fn stock(market: &Market) -> u64 {
    let station = market.schedule().station();
    let private = market
        .books()
        .iter()
        .map(|b| u64::from(b.food) + u64::from(b.custody.is_some()));
    u64::from(station.food.portions) + private.sum::<u64>()
}

pub(super) fn balance(start: &Market, day: &Day, a: &Account) -> u64 {
    day.audit().unwrap();
    assert!(day.response == Response::Arrived);
    assert_eq!(day.terms, TERMS);
    assert_eq!(day.receipts.len(), 100);
    assert_eq!(day.start, a.start);
    assert_eq!(start.schedule().station(), day.before);
    assert!(
        day.receipts
            .iter()
            .map(|r| &r.quote.opening)
            .eq(start.books())
    );
    assert_eq!(day.after.food, a.closed.food);
    assert_eq!(day.after.cash, a.closed.cash);
    assert_eq!(a.training, if day.start == 0 { 2 } else { 0 });
    assert_eq!(a.idle.is_some(), day.start > 0 && a.repairs == 0);
    let issued = a.produced + u64::from(a.training + a.repairs);
    let end = a.food + a.held + u64::from(a.closed.food.portions);
    let delta = (stock(start) + a.produced).abs_diff(end + a.meals + a.lost)
        + (a.cash + u64::from(a.closed.cash)).abs_diff(1_006_039)
        + (a.wages + u64::from(a.closed.cash)).abs_diff(day.before.cash.into())
        + (a.inputs + u64::from(a.closed.inputs)).abs_diff(day.before.inputs.into())
        + a.inputs.abs_diff(issued)
        + a.debt.abs_diff(a.rights)
        + a.payments.abs_diff(day.reserved.into())
        + a.delivered.abs_diff(day.lots.into())
        + a.held;
    assert_eq!(delta, 0);
    delta
}

fn home(day: &Day, actor: u32) -> u32 {
    let r = day.receipts.iter().find(|r| r.book.actor == actor).unwrap();
    let Home::Existing(id) = r.quote.resident.home else {
        panic!("unexpected plot")
    };
    id
}

fn participants(day: &Day, month: &Month, n: usize, p: &mut Participation) -> u64 {
    let mut workers = BTreeSet::new();
    for job in &day.work {
        let sale = job.production.unwrap();
        let id = sale.worker.id;
        workers.insert(id);
        p.wage(id, home(day, id), sale.paid);
    }
    for r in day.receipts.iter().filter(|r| r.delivered) {
        p.purchase(r.book.actor, home(day, r.book.actor));
    }
    for d in &month.guild().history()[n].deliveries {
        p.repair(d.customer, home(day, d.customer), d.provider, d.price);
    }
    workers.len() as u64
}

fn flows(day: &Day, month: &Month, n: usize) -> Flows {
    let a = &month.accounts()[n];
    let guild = month.guild();
    let i = &guild.inspections()[n];
    let trust = i
        .choice
        .is_some_and(|c| c.reason == Reason::Trust && c.provider.is_some());
    let usage = i.failures.iter().map(|f| u64::from(f.usage)).sum();
    let receipts = day.receipts.iter();
    let refused = receipts
        .clone()
        .filter(|r| r.quote.decision == Decision::Refused);
    assert_eq!(day.work.len(), 3);
    assert_eq!(a.repairs, u32::from(i.work.is_some()));
    assert_eq!(a.service_income, i.work.map_or(0, |w| w.delivery.price));
    Flows {
        people: day.receipts.len() as u64,
        hungry: receipts.filter(|r| r.hunger.points >= 1000).count() as u64,
        shifts: day.work.len() as u64,
        wages: a.wages,
        produced: a.produced,
        meals: a.meals,
        lost: a.lost,
        sales: a.delivered,
        refused: refused.count() as u64,
        demand: guild.history()[n].demand.into(),
        repairs: a.repairs.into(),
        income: a.service_income.into(),
        failures: i.failures.len() as u64,
        usage,
        rework: i.work.and_then(|w| w.rework).is_some().into(),
        heard: evidence::workshop(guild, n, day),
        trust: trust.into(),
    }
}

fn csv(mut row: String, fields: impl IntoIterator<Item = u64>, header: &str) -> String {
    for value in fields {
        write!(row, ",{value}").unwrap();
    }
    assert_eq!(row.split(',').count(), header.split(',').count());
    row
}

fn period(day: &Day, a: &Account, f: &Flows, workers: u64) -> Vec<u64> {
    let late = day
        .receipts
        .iter()
        .filter_map(|r| r.book.debt)
        .filter(|d| d.day < day.start)
        .map(|d| u64::from(d.amount))
        .sum();
    let mut data = vec![
        f.people, f.hungry, f.shifts, workers, f.wages, f.produced, f.meals, f.lost,
    ];
    data.extend([
        a.food,
        a.held,
        day.reserved.into(),
        day.lots.into(),
        f.sales,
        f.refused,
        a.payments,
    ]);
    data.extend([
        a.debt,
        a.rights,
        late,
        a.cash,
        a.closed.cash.into(),
        a.closed.inputs.into(),
    ]);
    data.extend([
        f.demand, f.repairs, f.income, f.failures, f.usage, f.rework, f.heard, f.trust,
    ]);
    data
}

impl Report {
    pub(super) fn read(
        &mut self,
        width: u32,
        seed: u64,
        start: &Market,
        m: &Month,
    ) -> (Totals, [u64; 9], u64) {
        let mut p = Participation::default();
        let mut total = Totals::default();
        let mut open = start;
        let mut delta = 0;
        for (n, day) in m.days().iter().enumerate() {
            let a = &m.accounts()[n];
            assert_eq!(day.start, n as u32 * 86400);
            let difference = balance(open, day, a);
            let f = flows(day, m, n);
            let workers = participants(day, m, n, &mut p);
            let mut data = period(day, a, &f, workers);
            data.push(difference);
            self.days
                .push(csv(format!("daily,{width},{seed},{}", n + 1), data, DAILY));
            total.add(f);
            delta += difference;
            open = m.closed(n).unwrap();
            assert_eq!(open.schedule().station(), a.closed);
        }
        assert!(open == m.guild().market());
        let distribution = p.distribution();
        total.client_homes = distribution[5];
        assert!(total.accepts(seed == CRISIS));
        let mut fields = total.flows.columns().to_vec();
        fields.extend(distribution);
        fields.extend([total.balances, delta]);
        fields.extend(evidence::incident(m));
        self.months
            .push(csv(format!("summary,{width},{seed}"), fields, SUMMARY));
        (total, distribution, delta)
    }

    /// Append the paired crisis observation to the calibration CSV.
    pub fn contrast(&mut self, width: u32, pair: [u32; 7]) {
        let label = format!("contrast,{width},{CRISIS},25,52");
        self.pairs.push(csv(label, pair.map(u64::from), CONTRAST));
    }

    /// Emit a complete calibration run after all width checks.
    pub fn print(self) {
        assert_eq!(
            (self.days.len(), self.months.len(), self.pairs.len()),
            (270, 9, 3)
        );
        for (header, rows) in [
            (DAILY, self.days),
            (SUMMARY, self.months),
            (CONTRAST, self.pairs),
        ] {
            println!("{header}");
            for row in rows {
                println!("{row}");
            }
        }
    }
}
