//! Routines proves one shift. The loan journal remains the only spendable
//! account after the handoff, with the production receipt as its wage input.
use super::*;
use hermeneutic_core::{
    loans::{Outcome, State},
    production::{Worker, Workshop},
    routines::{Horizon, Households, Journey, Offer, Period, Profile, Purpose, Routine, Visit},
    world_map::FoodSupply,
};

const FIFTH: u32 = 5 * DAY;
const TERM: Period = Period {
    from: SALE + 112,
    until: 31 * DAY,
};

fn profile(state: State, homes: &Households<'_>) -> Profile {
    let food = FoodSupply {
        place: 1,
        portions: homes.occupation().remaining,
    };
    let station = Workshop {
        revision: 0,
        closed_at: state.at.into(),
        food,
        inputs: 1,
        cash: state.payroll,
    };
    Profile {
        worker: Worker {
            id: 7,
            cash: state.debtor_cash,
        },
        residence: TERM,
        employer: 8,
        employment: Period { from: 0, ..TERM },
        station,
        ties: vec![],
        purchase: None,
    }
}

fn journey() -> Journey {
    let window = Period {
        from: FIFTH + 133,
        until: FIFTH + 139,
    };
    let shift = Offer {
        window,
        seconds: 5,
        inputs: 1,
        wage_per_second: 1,
    };
    Journey {
        event: 5001,
        leave: FIFTH + 125,
        shift,
        square: 1,
        // The daily cut before this trip is day four. The next increment
        // is posted at the day-five meal opportunity, after the return.
        hunger: 4800,
        loneliness: 2000,
        peer: None,
    }
}

fn archive_visit(job: &Routine<'_>, visit: &Visit, archive: &mut Vec<u8>) {
    proof::resolution(archive, visit.resolution);
    let work = job.profile();
    let t = visit.stay.period;
    let station = work.station;
    fields(
        archive,
        &[
            work.employer,
            work.employment.from,
            work.employment.until,
            visit.stay.person,
            visit.stay.place,
            t.from,
            t.until,
            visit.home_at,
            u32::try_from(visit.resolution.event.id).unwrap(),
            visit.word,
            station.revision,
            station.food.portions,
            station.inputs,
            station.cash,
            work.worker.cash,
        ],
    );
}

impl Run<'_> {
    pub(super) fn start(&self, state: State) -> Routine<'static> {
        let food = FoodSupply {
            place: 1,
            portions: 100,
        };
        let horizon = Horizon {
            food,
            from: 0,
            until: DAY,
        };
        let homes = Households::form(self.gpu, map(), horizon, self.width).unwrap();
        let job = Routine::start(self.gpu, &homes, profile(state, &homes), 91, self.width).unwrap();
        assert_eq!(job.home(), (1, 3));
        job
    }

    fn wage(&self, loan: &mut Contract, visit: &Visit) {
        let proof = visit.production.unwrap();
        assert_eq!((proof.paid, proof.produced, proof.consumed), (5, 1, 1));
        assert_eq!(proof.event, visit.resolution.event.id);
        assert_eq!(proof.workshop.closed_at, u64::from(FIFTH + 138));
        let paid = self.post(loan, visit.home_at, 8, Action::Wage(proof.paid));
        assert_eq!(paid.outcome, Outcome::Earned);
        assert_eq!(paid.state.debtor_cash, proof.worker.cash);
        assert_eq!(paid.state.payroll, proof.workshop.cash);
    }

    pub(super) fn shift(
        &self,
        job: Routine<'_>,
        loan: &mut Contract,
        keep: bool,
        archive: &mut Vec<u8>,
    ) -> Visit {
        let current = if keep {
            job
        } else {
            job.dismiss(self.gpu, FIFTH + 100, self.width).unwrap()
        };
        let next = current.step(self.gpu, journey(), self.width).unwrap();
        let [visit] = next.visits() else {
            panic!("one trip expected")
        };
        assert_eq!(visit.stay.period.from, FIFTH + 133);
        assert_eq!(visit.stay.period.until, FIFTH + 138);
        assert_eq!(visit.home_at, FIFTH + 146);
        assert_eq!(visit.offer.is_some(), keep);
        assert_eq!(visit.production.is_some(), keep);
        if visit.production.is_some() {
            assert_eq!(visit.purpose, Purpose::Work);
            self.wage(loan, visit);
        } else {
            assert_eq!(visit.purpose, Purpose::Search);
            assert_eq!(next.profile().employment.until, FIFTH + 100);
        }
        archive_visit(&next, visit, archive);
        visit.clone()
    }
}
