//! Transport fixtures only. No matching, hiring, production or travel on the host.
use super::*;
use crate::world_map::FoodSupply;

const OFFER: Offer = Offer {
    day: 0,
    index: 0,
    call_after: 90,
    minimum_skill: 0,
    release: false,
    available: true,
    access: true,
};

fn resident(actor: u32) -> Resident {
    Resident {
        account: Worker { id: actor, cash: 0 },
        home: Home::Existing(7),
        place: 0,
        skill: 5000,
        fixed: false,
        calendar: Calendar {
            actor,
            free: Period {
                from: 0,
                until: 8000,
            },
            hunger: Need::default(),
            debt: 3,
        },
    }
}

fn values() -> Values {
    Values {
        portions: 120,
        materials: 6,
        cash: 5000,
        seconds_per_portion: 600,
        inputs_per_portion: 2,
        wage_per_second: 1,
        vacancies: 1,
        tools: 0,
    }
}

fn schedule() -> Schedule {
    Schedule {
        clock: Clock {
            now: 0,
            seed: 9,
            cursor: 0,
            events: vec![],
        },
        station: Workshop {
            revision: 0,
            closed_at: 0,
            food: FoodSupply {
                place: 42,
                portions: 20,
            },
            inputs: 6,
            cash: 5000,
        },
        values: values(),
        slots: vec![Opening {
            building: 9,
            index: 0,
            from: 0,
            until: 3600,
        }],
        roads: [(
            0,
            Path {
                out: 40,
                back: 51,
                outbound: vec![7],
                returning: vec![8],
            },
        )]
        .into(),
        people: (0..100).map(resident).collect(),
        profiles: vec![],
        holder: None,
        history: vec![],
    }
}

fn reply() -> Vec<u32> {
    let mut row = vec![0, 3600, 90, 91, 691, 0, 2, 1, 0, 1, 1, 0, 0, 9, 42];
    row.extend([0, 11, 0, 40, 691, 742, 1, 1, 90, 250, 0, 0, 3, 5000]);
    row.extend([1, 10, 0, 40, 91, 142, 1, 0, 90, 250, 0, 0, 3, 5000]);
    for id in 2..100 {
        row.extend([id, 4, 0, 0, 0, 0, 0, 0, 0, 250, 0, 0, 3, 5000]);
    }
    row
}

#[test]
fn given_a_zero_actor_when_reading_a_grant_then_keep_the_person_and_both_legs() {
    let book = schedule();
    let request = book.request(OFFER).unwrap();
    assert_eq!(request.len(), 1220);
    assert_eq!(
        &request[20..32],
        &[0, 0, 5000, 0, 8000, 0, 0, 40, 51, 0, 3, 0]
    );
    let receipt = book.decode(OFFER, &reply()).unwrap();
    assert_eq!(receipt.report.selected, Some(0));
    assert_eq!(receipt.event.unwrap().actor, 0);
    assert_eq!(
        receipt.report.decisions[1]
            .trip
            .as_ref()
            .unwrap()
            .returning
            .routes,
        [8]
    );
    assert_eq!(format!("{book:?}"), "Schedule { .. }");
}

fn reject(index: usize, value: u32) {
    let mut words = reply();
    words[index] = value;
    assert!(matches!(schedule().decode(OFFER, &words), Err(BAD)));
}

#[test]
fn given_a_forged_appointment_when_confirming_then_refuse_the_census() {
    reject(8, 1);
    reject(11, 2);
    reject(9, 0);
    reject(6, 3);
    reject(12, 1);
    reject(4, 690);
}

#[test]
fn given_a_broken_trip_when_reading_then_refuse_the_phantom_encounter() {
    reject(15 + 3, 39);
    reject(15 + 4, 91);
    reject(15 + 5, 743);
    reject(15 + 7, 2);
    reject(15 + 8, 91);
    reject(29 + 7, 1);
}

#[test]
fn given_a_forged_person_when_reading_then_preserve_accounts_and_debt() {
    reject(29, 0);
    reject(15 + 10, 3600);
    reject(15 + 11, 600);
    reject(15 + 12, 0);
    reject(15 + 13, 5010);
    reject(43 + 1, 13);
    assert!(matches!(
        schedule().decode(OFFER, &reply()[..1414]),
        Err(BAD)
    ));
}

#[test]
fn given_a_confirmed_market_cut_when_resuming_then_preserve_the_updates_and_the_original() {
    let prior = schedule();
    let mut clock = prior.clock.clone();
    clock.now = 86400;
    clock.cursor = 1;
    let mut station = prior.station;
    station.revision = 1;
    station.food.portions = 19;
    station.cash = 5010;
    let mut people = prior.people.clone();
    people[2].calendar.hunger = Need {
        points: 301,
        remainder: 40,
    };
    people[2].calendar.free = Period {
        from: 86400,
        until: 90000,
    };
    people[2].account.cash = 17;
    people.reverse();
    let next = prior.resume(&clock, station, &people).unwrap();
    assert_eq!(next.clock(), &clock);
    assert_eq!(next.station(), station);
    assert_eq!(next.people()[2].calendar.hunger.points, 301);
    assert_eq!(next.people()[2].account.cash, 17);
    assert_eq!(next.holder(), prior.holder());
    assert_eq!(prior.station.food.portions, 20);
    assert_eq!(
        next.resume(&prior.clock, prior.station, &prior.people),
        Err(Error::Reference)
    );
}

#[test]
fn given_a_changed_branch_or_identity_when_resuming_then_refuse_the_whole_cut() {
    let book = schedule();
    let mut clock = book.clock.clone();
    clock.seed = 45;
    assert_eq!(
        book.resume(&clock, book.station, &book.people),
        Err(Error::Reference)
    );
    let mut station = book.station;
    station.food.place = 77;
    assert_eq!(
        book.resume(&book.clock, station, &book.people),
        Err(Error::Reference)
    );
    let mut people = book.people.clone();
    people[0].place = 77;
    assert_eq!(
        book.resume(&book.clock, book.station, &people),
        Err(Error::Reference)
    );
    people[0] = people[1];
    assert_eq!(
        book.resume(&book.clock, book.station, &people),
        Err(Error::Reference)
    );
}

#[test]
fn given_a_forged_application_when_the_offer_was_withdrawn_then_refuse_the_shift() {
    let closed = Offer {
        available: false,
        ..OFFER
    };
    assert!(matches!(schedule().decode(closed, &reply()), Err(BAD)));
}

#[test]
fn given_a_forged_application_when_the_minimum_exceeds_the_skill_then_refuse_the_shift() {
    let qualified = Offer {
        minimum_skill: 5001,
        ..OFFER
    };
    assert!(matches!(schedule().decode(qualified, &reply()), Err(BAD)));
}

#[test]
fn given_a_forged_application_when_a_fixed_post_is_held_then_refuse_the_shift() {
    let mut book = schedule();
    book.people[0].fixed = true;
    assert!(matches!(book.decode(OFFER, &reply()), Err(BAD)));
}

#[test]
fn given_a_forged_application_when_the_contract_is_reserved_then_refuse_the_competing_trip() {
    let mut book = schedule();
    book.holder = Some(0);
    assert!(matches!(book.decode(OFFER, &reply()), Err(BAD)));
}

#[test]
fn given_multiple_cycles_when_encoding_then_bind_the_whole_interval_and_materials() {
    let original = schedule();
    let expanded = original.screening(3).unwrap();
    let input = expanded.request(OFFER).unwrap();
    assert_eq!(&input[13..16], &[1800, 6, 1]);
    assert_eq!(original.screening(0), Err(Error::Reference));
    assert_eq!(original.screening(u32::MAX), Err(Error::Reference));
    assert_eq!(original.screening(1).unwrap(), original);
    assert_eq!(original.values.seconds_per_portion, 600);
    assert_eq!(original.values.inputs_per_portion, 2);
    assert!(expanded.decode(OFFER, &reply()).is_err());
}

// Complete static payroll boundary for the market transport controls.
// An actor with ID zero supplied a six-portion lot in one granted block.
pub(crate) fn household_fixture() -> (Schedule, Schedule, Values) {
    let mut initial = schedule();
    initial.station.inputs = 11;
    initial.values = Values {
        portions: 20,
        seconds_per_portion: 100,
        inputs_per_portion: 1,
        ..values()
    };
    for p in &mut initial.people {
        p.home = Home::Existing(p.account.id + 1);
        p.calendar.free.until = 86400;
    }
    initial.people[1].account.cash = 5;
    let mut frame = reply();
    frame[26 + 14] = 5;
    let receipt = initial.screening(6).unwrap().decode(OFFER, &frame).unwrap();
    let mut report = receipt.report;
    let mut after = initial.clone();
    after.people[0].account.cash = 600;
    after.clock.now = 3600;
    after.station = Workshop {
        revision: 1,
        closed_at: 691,
        food: FoodSupply {
            place: 42,
            portions: 26,
        },
        inputs: 5,
        cash: 4400,
    };
    report.grant = Some(Resolution {
        event: receipt.event.unwrap(),
        granted: true,
        draw: 7,
    });
    report.production = Some(Production {
        workshop: after.station,
        worker: after.people[0].account,
        event: 3600,
        seconds: 600,
        produced: 6,
        consumed: 6,
        paid: 600,
    });
    after.history.push(report);
    (initial, after.clone(), after.values)
}

impl Schedule {
    pub(crate) fn test_reports(&mut self, reports: Vec<Report>) {
        self.history = reports;
    }
}
