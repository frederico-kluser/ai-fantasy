//! Phases, copies and granularity of a batch written out by hand.

use hermeneutic_memory::{Buffer, Column, Cost, Grain, Invalid, Life, Place, Plan, Purpose, Rows};

const FACTS: &[Column] = &[
    Column::of::<u8>("tag"),
    Column::of::<u64>("epoch"),
    Column::of::<u16>("level"),
];
const SLOT: &[Column] = &[Column::of::<u32>("slot")];
const EXACT: Grain = Grain { device: 1, host: 1 };

fn buffer(name: &'static str, purpose: Purpose, place: Place, first: usize, last: usize) -> Buffer {
    Buffer {
        name,
        purpose,
        place,
        rows: Rows { fixed: 0, each: 1 },
        columns: FACTS,
        copies: 1,
        life: Life { first, last },
    }
}

// Rows of 64 bytes at five units, by the first drawing of the layout tests.
fn batch() -> Plan {
    Plan {
        phases: &["upload", "step", "read"],
        buffers: vec![
            buffer("staging", Purpose::Transfer, Place::Pinned, 0, 0),
            buffer("published", Purpose::Published, Place::Device, 0, 2),
            Buffer {
                columns: SLOT,
                ..buffer("index", Purpose::Index, Place::Device, 1, 1)
            },
            buffer("next", Purpose::Next, Place::Device, 1, 2),
            buffer("scratch", Purpose::Scratch, Place::Device, 1, 1),
            Buffer {
                copies: 2,
                ..buffer("queue", Purpose::Reader, Place::Device, 1, 2)
            },
            buffer("reply", Purpose::Reader, Place::Pageable, 2, 2),
        ],
        grain: EXACT,
    }
}

fn cost(device: u64, pinned: u64, pageable: u64) -> Cost {
    Cost {
        device,
        pinned,
        pageable,
    }
}

#[test]
fn given_every_purpose_when_priced_then_each_phase_adds_only_what_is_alive() {
    let price = batch().price(5).unwrap();

    // upload: published. step: published, index, next, scratch, two queues.
    // read: published, next, two queues.
    assert_eq!(
        price.phases,
        [
            cost(64, 64, 0),
            cost(64 + 20 + 64 + 64 + 128, 0, 0),
            cost(64 + 64 + 128, 0, 64),
        ]
    );
}

#[test]
fn given_a_priced_batch_when_the_fields_are_added_then_no_byte_is_unexplained() {
    let plan = Plan {
        grain: Grain {
            device: 4096,
            host: 512,
        },
        ..batch()
    };
    for line in plan.price(5).unwrap().lines {
        let fields: u64 = line.layout.spans.iter().map(|s| s.padding + s.bytes).sum();

        assert_eq!(
            fields + line.layout.tail + line.slack,
            line.reserved(),
            "{}",
            line.buffer.name
        );
    }
}

#[test]
fn given_a_granularity_when_priced_then_every_copy_is_rounded_on_its_own() {
    let plan = Plan {
        grain: Grain {
            device: 100,
            host: 1,
        },
        ..batch()
    };

    // Four buffers and two queues round to 100 bytes each.
    assert_eq!(plan.price(5).unwrap().phases[1], cost(600, 0, 0));
}

#[test]
fn given_no_units_when_priced_then_only_fixed_rows_cost() {
    let mut plan = batch();
    plan.buffers[1].rows = Rows { fixed: 5, each: 0 };

    assert_eq!(plan.price(0).unwrap().phases, [cost(64, 0, 0); 3]);
}

#[test]
fn given_fixed_and_variable_rows_when_priced_then_both_are_counted() {
    let plan = Plan {
        buffers: vec![Buffer {
            columns: SLOT,
            rows: Rows { fixed: 3, each: 2 },
            ..buffer("index", Purpose::Index, Place::Device, 0, 0)
        }],
        ..batch()
    };

    assert_eq!(plan.price(4).unwrap().phases[0].device, 44);
}

#[test]
fn given_dimensions_beyond_the_type_when_priced_then_every_product_and_sum_is_refused() {
    let change = |edit: fn(&mut Plan)| {
        let mut plan = batch();
        edit(&mut plan);
        plan.price(2)
    };

    let rows = change(|p| p.buffers[1].rows.each = u64::MAX);
    let fixed = change(|p| {
        p.buffers[1].rows = Rows {
            fixed: u64::MAX,
            each: 1,
        }
    });
    let copies = change(|p| p.buffers[1].copies = u64::MAX);
    let grain = change(|p| p.grain.device = 0);
    let phase = change(|p| {
        p.buffers[1].copies = 1 << 58;
        p.buffers[3].copies = 1 << 58;
    });

    for refused in [rows, fixed, copies, grain, phase] {
        assert_eq!(refused, Err(Invalid::Overflow));
    }
}

#[test]
fn given_a_lifetime_outside_the_phases_when_priced_then_it_is_never_free_of_charge() {
    for (first, last) in [(0, 3), (3, 3), (2, 1), (3, 2), (0, usize::MAX)] {
        let mut plan = batch();
        plan.buffers[1].life = Life { first, last };

        assert_eq!(plan.price(5), Err(Invalid::Life), "{first}..={last}");
    }
}

#[test]
fn given_a_price_when_asking_for_the_peak_then_each_kind_of_memory_has_its_own_maximum() {
    assert_eq!(batch().price(5).unwrap().peak(), cost(340, 64, 64));

    // The same reply, alive only before the last phase.
    let mut early = batch();
    early.buffers[6].life = Life { first: 1, last: 1 };
    assert_eq!(early.price(5).unwrap().peak(), cost(340, 64, 64));
}
