//! A shift, two continuations and the first missed encounter.
use hermeneutic_core::{
    LocalGpu, Refusal,
    clock::{Clock, Event},
    planning::MealContext,
    production::{ProductionError, Worker, Workshop},
    resident::{Activity, Resident, Traits},
    routines::{
        Error, Horizon, Households, Journey, Meeting, Offer, Period, Presence, Profile, Purpose,
        Role, Routine, Tie, Visit,
    },
    society::SocietyError,
    trade::{Order, Terms, Trade, sale_slot},
    world_map::{Building, FoodSupply, Readiness, Route, Scenario, WorldMap},
};

fn housing(gpu: &LocalGpu, width: u32, capacity: u32) {
    let source = [Building {
        id: 8,
        place: 11,
        capacity,
    }];
    let buildings = source;
    let scenario = Scenario {
        population: 100,
        crisis: true,
    };
    let map = WorldMap::import(&[11], &buildings, &[], scenario).unwrap();
    let food = FoodSupply {
        place: 11,
        portions: 60,
    };
    let homes = Households::form(
        gpu,
        map,
        Horizon {
            food,
            from: 0,
            until: 86400,
        },
        width,
    )
    .unwrap();
    assert_eq!(map.buildings(), source);
    if capacity == 100 {
        assert_eq!(homes.occupation().readiness, Readiness::Crisis);
        assert_eq!(homes.occupation().shortage, 40);
    } else {
        assert_eq!(
            homes.occupation().readiness,
            Readiness::Housing { missing: 1 }
        );
    }
}

const BOUGHT: u32 = 194400;
const FIRST: u32 = 280800;
const SECOND: u32 = 367200;
const ANA: Worker = Worker { id: 7, cash: 10 };
const TERM: Period = Period {
    from: BOUGHT,
    until: 30 * 86400,
};
const SITES: [u32; 3] = [11, 42, 77];
const HOUSES: [Building; 2] = [
    Building {
        id: 8,
        place: 11,
        capacity: 3,
    },
    Building {
        id: 2,
        place: 42,
        capacity: 6,
    },
];
const PATHS: [Route; 4] = [
    Route {
        id: 5,
        from: 11,
        to: 42,
        seconds: 120,
    },
    Route {
        id: 6,
        from: 42,
        to: 11,
        seconds: 90,
    },
    Route {
        id: 7,
        from: 11,
        to: 77,
        seconds: 20,
    },
    Route {
        id: 8,
        from: 77,
        to: 11,
        seconds: 40,
    },
];

fn imported(gpu: &LocalGpu, width: u32) -> Households<'static> {
    let scenario = Scenario {
        population: 9,
        crisis: true,
    };
    let map = WorldMap::import(&SITES, &HOUSES, &PATHS, scenario).unwrap();
    let food = FoodSupply {
        place: 42,
        portions: 6,
    };
    let horizon = Horizon {
        food,
        from: 0,
        until: 86400,
    };
    let homes = Households::form(gpu, map, horizon, width).unwrap();
    assert_eq!(homes.map().places(), SITES);
    assert_eq!(homes.map().routes(), PATHS);
    assert_eq!(homes.map().buildings(), HOUSES);
    let family = homes.occupation().homes[1];
    assert_eq!((family.building, family.first, family.count), (8, 6, 3));
    homes
}

fn maps(gpu: &LocalGpu, width: u32) {
    housing(gpu, width, 100);
    housing(gpu, width, 99);
    let scenario = Scenario {
        population: 3,
        crisis: false,
    };
    let generated = gpu.generate_map(91, 2, scenario, width).unwrap();
    let original = generated.clone();
    let food = FoodSupply {
        place: 0,
        portions: 3,
    };
    let horizon = Horizon {
        food,
        from: 0,
        until: 86400,
    };
    let homes = Households::form(gpu, generated.view(), horizon, width).unwrap();
    assert_eq!(generated, original);
    assert_eq!(homes.occupation().readiness, Readiness::Ready);
    assert_eq!(homes.horizon(), horizon);
    println!(
        "maps width={width} population=100 food=60 deficit=40 missing_beds=1 horizon=86400 generated=ready"
    );
}

fn station(place: u32, portions: u32) -> Workshop {
    Workshop {
        revision: 0,
        closed_at: 0,
        food: FoodSupply { place, portions },
        inputs: 6,
        cash: 500,
    }
}

fn market_clock() -> Clock {
    let (phase, resource) = sale_slot(11);
    let now = u64::from(BOUGHT);
    let bid = Event {
        id: 1,
        actor: 7,
        phase,
        resource,
        priority: 1,
        start: now,
        due: now,
    };
    Clock {
        now: 0,
        seed: 90,
        cursor: 0,
        events: vec![bid],
    }
}

fn credit(gpu: &LocalGpu, homes: &Households<'_>, width: u32) -> Trade {
    let tick = gpu
        .advance_clock(&market_clock(), BOUGHT.into(), width)
        .unwrap();
    let ana = Resident::new(7, 0, Traits::default());
    let rows = [ana.during(Activity::Wait)];
    let people = gpu
        .advance_residents(&rows, &tick.clock, &[], width)
        .unwrap();
    let context = MealContext {
        map: homes.map(),
        occupation: homes.occupation(),
        place: 11,
    };
    let plan = gpu.plan_meal(&people[0], context, width).unwrap();
    let order = Order {
        revision: 0,
        buyer: ANA,
        plan: &plan,
        bid: tick.resolved[0],
        price: 300,
        terms: Terms::Credit { due: 432000 },
    };
    let trade = gpu.buy(station(11, 1), order, width).unwrap();
    assert_eq!(trade.sale.debt(), 300);
    trade
}

fn begin(gpu: &LocalGpu, width: u32) -> Routine<'static> {
    let homes = imported(gpu, width);
    let trade = credit(gpu, &homes, width);
    let ties = [6, 8].map(|person| Tie {
        role: Role::Relative(person),
        place: 11,
        period: TERM,
    });
    let profile = Profile {
        worker: trade.buyer,
        purchase: Some(trade.sale),
        employer: 1,
        residence: TERM,
        employment: TERM,
        station: station(42, homes.occupation().remaining),
        ties: ties.to_vec(),
    };
    let mut invalid = profile.clone();
    invalid.ties[0].role = Role::Relative(7);
    assert_eq!(
        Routine::start(gpu, &homes, invalid, 91, width),
        Err(Error::Device(SocietyError::Refused(Refusal::Missing)))
    );
    let state = Routine::start(gpu, &homes, profile, 91, width).unwrap();
    assert_eq!(state.home(), (8, 11));
    assert_eq!(state.profile().ties, ties);
    state
}

fn day(event: u32, leave: u32) -> Journey {
    let window = Period {
        from: leave + 100,
        until: leave + 180,
    };
    let shift = Offer {
        window,
        seconds: 120,
        inputs: 3,
        wage_per_second: 2,
    };
    let period = Period {
        from: leave + 150,
        until: leave + 210,
    };
    let peer = Some(Presence {
        person: 2,
        place: 42,
        period,
    });
    Journey {
        event,
        leave,
        shift,
        square: 77,
        hunger: 1500,
        loneliness: 2000,
        peer,
    }
}

fn prefix(gpu: &LocalGpu, width: u32) -> Routine<'static> {
    let state = begin(gpu, width);
    let first = day(2, FIRST);
    let mut missing = first;
    missing.shift.inputs = 7;
    assert_eq!(
        state.step(gpu, missing, width),
        Err(Error::Production(ProductionError::Refused(
            Refusal::Missing
        )))
    );
    assert_eq!((state.clock().cursor, state.profile().worker.cash), (0, 10));
    let common = state.step(gpu, first, width).unwrap();
    let first_visit = &common.visits()[0];
    let payment = first_visit.production.unwrap();
    assert_eq!(first_visit.offer, Some(first.shift));
    assert_eq!(first_visit.purpose, Purpose::Work);
    assert_eq!(
        first_visit.meeting,
        Some(Meeting {
            person: 2,
            at: 280950
        })
    );
    assert_eq!(
        (payment.consumed, payment.produced, payment.paid),
        (3, 1, 240)
    );
    assert_eq!((payment.workshop.cash, payment.worker.cash), (260, 250));
    assert_eq!(payment.workshop.closed_at, 281040);
    assert_eq!(common.clock().now, 281130);
    assert_eq!(
        common.dismiss(gpu, FIRST, width),
        Err(Error::Device(SocietyError::Refused(Refusal::Time)))
    );
    common
}

fn alternatives(gpu: &LocalGpu, state: &Routine<'_>, width: u32) {
    let next = day(3, SECOND);
    let hungry = Journey {
        hunger: 9500,
        ..next
    };
    let rest = state.step(gpu, hungry, width).unwrap();
    assert_eq!(rest.visits()[1].purpose, Purpose::Home);
    assert_eq!(rest.visits()[1].offer, Some(next.shift));
    assert_eq!(rest.profile().worker.cash, 250);
    let mut late = next;
    late.shift.window.until = SECOND + 120;
    let missed = state.step(gpu, late, width).unwrap();
    assert_eq!(missed.visits()[1].purpose, Purpose::Search);
    assert!(missed.visits()[1].production.is_none());
    let lonely = Journey {
        loneliness: 9000,
        peer: None,
        ..next
    };
    let company = state.step(gpu, lonely, width).unwrap();
    assert_eq!(company.visits()[1].purpose, Purpose::Company);
    assert!(company.visits()[1].meeting.is_none());
}

fn branches(gpu: &LocalGpu, common: &Routine<'_>, width: u32) {
    let next = day(3, SECOND);
    let dismissed = common.dismiss(gpu, SECOND - 1, width).unwrap();
    let lost = dismissed.step(gpu, next, width).unwrap();
    let kept = common.step(gpu, next, width).unwrap();
    assert_eq!(lost.visits()[..1], *common.visits());
    assert_eq!(kept.visits()[..1], *common.visits());
    assert_eq!(lost.profile().worker.cash, 250);
    assert_eq!(kept.profile().worker.cash, 490);
    assert_eq!(lost.profile().purchase.unwrap().debt(), 300);
    assert_eq!(lost.profile().purchase, kept.profile().purchase);
    assert_eq!(lost.profile().station, common.profile().station);
    first_difference(&lost.visits()[1], &kept.visits()[1], width);
}

fn first_difference(a: &Visit, b: &Visit, width: u32) {
    assert_eq!(a.word, b.word);
    assert_eq!(a.resolution.draw, b.resolution.draw);
    assert_eq!(a.purpose, Purpose::Search);
    assert_eq!(a.offer, None);
    assert_eq!(a.production, None);
    assert_eq!(a.meeting, None);
    assert_eq!(b.production.unwrap().paid, 240);
    assert_eq!(
        b.meeting,
        Some(Meeting {
            person: 2,
            at: 367350
        })
    );
    assert_eq!((a.stay.place, b.stay.place), (77, 42));
    assert_eq!((a.home_at, b.home_at), (367380, 367530));
    let arrival = a.arrival(12);
    assert_eq!(
        (arrival.place, arrival.target, arrival.amount),
        (77, None, None)
    );
    println!(
        "pay width={width} worker=7 paid=240 made=1 inputs=3 missing=refused retroactive=refused cash=250/490 debt=300"
    );
    println!(
        "visits width={width} event=3 search=77 work=42 lost_peer=2 at=367350 hunger=home late=search company=alone draws=equal"
    );
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        maps(&gpu, width);
        let state = prefix(&gpu, width);
        alternatives(&gpu, &state, width);
        branches(&gpu, &state, width);
    }
}
