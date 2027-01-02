//! The approval test consumes observations only, with independent monthly limits.
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
};

/// Accept only the optional calibration indicator export switch.
pub fn requested(mut args: impl Iterator<Item = OsString>) -> Option<bool> {
    match (args.next(), args.next()) {
        (None, None) => Some(false),
        (Some(key), None) if key == "--indicators" => Some(true),
        _ => None,
    }
}

#[derive(Default)]
pub(super) struct Flows {
    pub people: u64,
    pub hungry: u64,
    pub shifts: u64,
    pub wages: u64,
    pub produced: u64,
    pub meals: u64,
    pub lost: u64,
    pub sales: u64,
    pub refused: u64,
    pub demand: u64,
    pub repairs: u64,
    pub income: u64,
    pub failures: u64,
    pub usage: u64,
    pub rework: u64,
    pub heard: u64,
    pub trust: u64,
}

impl Flows {
    pub fn columns(&self) -> [u64; 17] {
        [
            self.people,
            self.hungry,
            self.shifts,
            self.wages,
            self.produced,
            self.meals,
            self.lost,
            self.sales,
            self.refused,
            self.demand,
            self.repairs,
            self.income,
            self.failures,
            self.usage,
            self.rework,
            self.heard,
            self.trust,
        ]
    }

    fn activity(&self) -> bool {
        self.shifts == 90
            && self.wages == 86400
            && self.produced == 1440
            && self.sales >= 250
            && self.repairs >= 10
            && self.rework > 0
            && self.heard > 0
    }
}

#[derive(Default)]
pub(super) struct Totals {
    pub flows: Flows,
    pub client_homes: u64,
    pub balances: u64,
}

impl Totals {
    pub fn add(&mut self, day: Flows) {
        let f = &mut self.flows;
        f.people += day.people;
        f.hungry += day.hungry;
        f.shifts += day.shifts;
        f.wages += day.wages;
        f.produced += day.produced;
        f.meals += day.meals;
        f.lost += day.lost;
        f.sales += day.sales;
        f.refused += day.refused;
        f.demand += day.demand;
        f.repairs += day.repairs;
        f.income += day.income;
        f.failures += day.failures;
        f.usage += day.usage;
        f.rework += day.rework;
        f.heard += day.heard;
        f.trust += day.trust;
        self.balances += 1;
    }

    pub fn accepts(&self, crisis: bool) -> bool {
        let meals = if crisis { 900..=1500 } else { 950..=1540 };
        let f = &self.flows;
        self.balances == 30
            && f.people == 3000
            && (2500..=3000).contains(&f.hungry)
            && meals.contains(&f.meals)
            && f.activity()
            && self.client_homes >= 2
    }
}

#[derive(Default)]
pub(super) struct Participation {
    workers: BTreeSet<u32>,
    work_homes: BTreeSet<u32>,
    buyers: BTreeSet<u32>,
    buyer_homes: BTreeSet<u32>,
    clients: BTreeSet<u32>,
    client_homes: BTreeSet<u32>,
    providers: BTreeSet<u32>,
    income: BTreeMap<u32, u64>,
}

impl Participation {
    pub fn wage(&mut self, actor: u32, home: u32, paid: u32) {
        self.workers.insert(actor);
        self.work_homes.insert(home);
        *self.income.entry(actor).or_default() += u64::from(paid);
    }

    pub fn purchase(&mut self, actor: u32, home: u32) {
        self.buyers.insert(actor);
        self.buyer_homes.insert(home);
    }

    pub fn repair(&mut self, actor: u32, home: u32, provider: u32, price: u32) {
        self.clients.insert(actor);
        self.client_homes.insert(home);
        self.providers.insert(provider);
        *self.income.entry(provider).or_default() += u64::from(price);
    }

    pub fn distribution(&self) -> [u64; 9] {
        [
            self.workers.len() as u64,
            self.work_homes.len() as u64,
            self.buyers.len() as u64,
            self.buyer_homes.len() as u64,
            self.clients.len() as u64,
            self.client_homes.len() as u64,
            self.providers.len() as u64,
            self.income.len() as u64,
            self.income.values().copied().max().unwrap_or_default(),
        ]
    }
}
