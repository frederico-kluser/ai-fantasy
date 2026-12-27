//! Exact boundaries of the qualification protocol. No sensor or allocation.

use hermeneutic_memory::{
    Budget, Buffer, Column, Cost, GIB, Grain, Life, Limit, Limits, MIB, Place, Plan, Price,
    Purpose, Reading, Refusal, Rows,
};

const BYTE: &[Column] = &[Column::of::<u8>("byte")];
const PAGE: &[Column] = &[Column {
    name: "page",
    width: MIB,
    align: MIB,
}];

fn buffer(place: Place, columns: &'static [Column], phase: usize) -> Buffer {
    Buffer {
        name: "state",
        purpose: Purpose::Published,
        place,
        rows: Rows { fixed: 0, each: 1 },
        columns,
        copies: 1,
        life: Life {
            first: phase,
            last: phase,
        },
    }
}

fn plan(place: Place, columns: &'static [Column]) -> Plan {
    Plan {
        phases: &["idle", "step"],
        buffers: vec![buffer(place, columns, 1)],
        grain: Grain { device: 1, host: 1 },
    }
}

fn price(place: Place, bytes: u64) -> Price {
    plan(place, BYTE).price(bytes).unwrap()
}

fn idle() -> Budget {
    Budget {
        limits: Limits::REFERENCE,
        context: Cost::default(),
        reading: Reading {
            used: Cost::default(),
            device: 8 * GIB,
            ram: 31 * GIB,
        },
    }
}

/// 400 MiB held by the process and 6,100 MiB free on the adapter.
fn example() -> Budget {
    let mut budget = idle();
    budget.reading.used.device = 400 * MIB;
    budget.reading.device = 6100 * MIB;
    budget
}

#[test]
fn given_the_protocol_example_when_asking_for_4052_mib_then_it_fits_and_4053_does_not() {
    let pages = plan(Place::Device, PAGE);

    assert!(example().admit(&pages.price(4052).unwrap()).is_ok());
    assert_eq!(
        example().admit(&pages.price(4053).unwrap()),
        Err(vec![Refusal {
            phase: "step",
            limit: Limit::Headroom,
            needed: 4053 * MIB,
            room: 4052 * MIB,
        }])
    );
}

#[test]
fn given_the_protocol_example_when_searching_then_the_largest_profile_is_4052_pages() {
    assert_eq!(example().largest(&plan(Place::Device, PAGE)), Some(4052));
}

#[test]
fn given_the_protocol_example_when_one_byte_is_added_then_exactly_one_byte_is_missing() {
    let room = 4052 * MIB;

    assert!(example().admit(&price(Place::Device, room)).is_ok());
    let refused = example()
        .admit(&price(Place::Device, room + 1))
        .unwrap_err();
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].missing(), 1);
}

fn reading(change: fn(&mut Reading)) -> Budget {
    let mut budget = idle();
    change(&mut budget.reading);
    budget
}

// Each row leaves a single smallest ceiling, with its room worked out by hand.
#[test]
fn given_each_smallest_ceiling_when_one_byte_exceeds_it_then_that_ceiling_refuses() {
    let device = reading(|r| r.used.device = 3000 * MIB);
    let probe = Budget {
        limits: Limits::PROBE,
        ..idle()
    };
    let group = reading(|r| {
        r.used.pinned = 100 * MIB;
        r.used.pageable = 900 * MIB;
    });
    let scarce = reading(|r| r.ram = 11 * GIB);
    let cases = [
        (device, Place::Device, Limit::Device, 2120 * MIB),
        (example(), Place::Device, Limit::Headroom, 4052 * MIB),
        (probe, Place::Device, Limit::Buffers, 16 * MIB),
        (group, Place::Pageable, Limit::Rss, 3096 * MIB),
        (group, Place::Pinned, Limit::Pinned, 156 * MIB),
        (scarce, Place::Pageable, Limit::Ram, GIB - 1),
    ];
    for (budget, place, limit, room) in cases {
        assert!(budget.admit(&price(place, room)).is_ok(), "{limit:?}");
        assert_eq!(
            budget.admit(&price(place, room + 1)),
            Err(vec![Refusal {
                phase: "step",
                limit,
                needed: room + 1,
                room,
            }])
        );
    }
}

#[test]
fn given_a_measured_context_when_admitting_then_it_is_charged_apart_from_the_buffers() {
    let budget = Budget {
        limits: Limits::PROBE,
        context: Cost {
            device: 512 * MIB,
            pinned: 0,
            pageable: 300 * MIB,
        },
        ..idle()
    };
    let probe = price(Place::Device, 16 * MIB);

    assert_eq!(probe.peak().device, 16 * MIB);
    assert_eq!(
        budget.admit(&probe),
        Ok(Cost {
            device: 528 * MIB,
            pinned: 0,
            pageable: 300 * MIB,
        })
    );
}

#[test]
fn given_a_context_that_uses_the_margin_when_admitting_then_the_batch_is_refused() {
    let mut budget = example();
    budget.context.device = 1;

    let refused = budget.admit(&price(Place::Device, 4052 * MIB)).unwrap_err();
    assert_eq!(refused[0].missing(), 1);
}

#[test]
fn given_two_kinds_of_shortage_when_refusing_then_each_ceiling_is_reported_once() {
    let mut both = plan(Place::Device, PAGE);
    both.buffers.push(buffer(Place::Device, PAGE, 0));
    both.buffers.push(buffer(Place::Pinned, PAGE, 0));

    let refused = example().admit(&both.price(4100).unwrap()).unwrap_err();
    let limits: Vec<_> = refused.iter().map(|r| (r.limit, r.phase)).collect();
    assert_eq!(
        limits,
        [
            (Limit::Headroom, "idle"),
            (Limit::Rss, "idle"),
            (Limit::Pinned, "idle"),
        ]
    );
}

#[test]
fn given_a_reading_already_over_a_ceiling_when_admitting_then_no_byte_fits() {
    let mut budget = idle();
    budget.reading.used.device = 6000 * MIB;

    assert!(budget.admit(&price(Place::Device, 0)).is_ok());
    assert!(budget.admit(&price(Place::Device, 1)).is_err());
}

#[test]
fn given_a_demand_that_saturates_when_admitting_then_it_is_refused_instead_of_wrapping() {
    let mut budget = idle();
    budget.context = Cost {
        device: u64::MAX,
        pinned: u64::MAX,
        pageable: u64::MAX,
    };

    assert_eq!(budget.admit(&price(Place::Device, 1)).unwrap_err().len(), 5);
}

#[test]
fn given_a_small_ceiling_when_searching_then_every_smaller_profile_fits_and_no_larger_one() {
    const FACTS: &[Column] = &[
        Column::of::<u8>("tag"),
        Column::of::<u64>("epoch"),
        Column::of::<u16>("level"),
    ];
    let mut budget = idle();
    budget.limits.device = 4096;
    let plan = Plan {
        grain: Grain {
            device: 256,
            host: 1,
        },
        ..plan(Place::Device, FACTS)
    };
    let largest = budget.largest(&plan).unwrap();
    let fits: Vec<_> = (0..1000)
        .filter(|&units| budget.admit(&plan.price(units).unwrap()).is_ok())
        .collect();

    assert_eq!(fits, (0..=largest).collect::<Vec<_>>());
    assert!(largest > 0);
}

#[test]
fn given_a_search_when_the_request_is_too_large_then_the_request_itself_never_changes() {
    let plan = plan(Place::Device, PAGE);
    let before = plan.clone();

    let largest = example().largest(&plan).unwrap();
    assert!(example().admit(&plan.price(5000).unwrap()).is_err());
    assert_eq!((plan, largest), (before, 4052));
}

#[test]
fn given_fixed_buffers_that_do_not_fit_when_searching_then_there_is_no_profile() {
    let mut fixed = plan(Place::Device, PAGE);
    fixed.buffers[0].rows = Rows {
        fixed: 5121,
        each: 1,
    };

    assert_eq!(idle().largest(&fixed), None);
}

#[test]
fn given_dimensions_that_overflow_when_searching_then_the_limit_is_still_found() {
    let mut steep = plan(Place::Device, PAGE);
    steep.buffers[0].rows.each = u64::MAX / 2;

    assert_eq!(idle().largest(&steep), Some(0));
}
