//! Reservations of the memory probe, the smallest batch with two revisions.
//!
//! The probe exists to compare this module with the device. The driver takes
//! its phases and buffers from here, so a reservation missing from the plan
//! cannot be made and one that costs more than its line shows up as a peak
//! above the price.

use crate::layout::Column;
use crate::plan::{Buffer, Grain, Life, Place, Plan, Purpose, Rows};

/// Phases in execution order. Each one needs its own authorization.
pub const PHASES: [&str; 5] = ["upload", "index", "step", "publish", "download"];

const UPLOAD: usize = 0;
const LOOKUP: usize = 1;
const STEP: usize = 2;
const PUBLISH: usize = 3;
const DOWNLOAD: usize = 4;

/// Position of the root record in [`Plan::buffers`].
pub const ROOT: usize = 0;
/// Position of the revision that readers may observe.
pub const PUBLISHED: usize = 1;
/// Position of the lookup permutation.
pub const INDEX: usize = 2;
/// Position of the revision under construction.
pub const NEXT: usize = 3;
/// Position of the temporary column.
pub const SCRATCH: usize = 4;
/// Position of the rows copied for the reader.
pub const QUEUE: usize = 5;

/// Readings that travel before the rows, as 64-bit words.
pub const READINGS: u64 = 13;

/// Fields of one published row.
pub const FACT: [Column; 3] = [
    Column::of::<u8>("tag"),
    Column::of::<u64>("epoch"),
    Column::of::<u16>("level"),
];

// The driver takes 2 MiB from the adapter for a new block and Linux backs the
// host copies with 4 KiB pages.
const GRAIN: Grain = Grain {
    device: 2 * crate::MIB,
    host: 4096,
};

const fn during(first: usize, last: usize) -> Life {
    Life { first, last }
}

const fn device(
    name: &'static str,
    purpose: Purpose,
    columns: &'static [Column],
    life: Life,
) -> Buffer {
    Buffer {
        name,
        purpose,
        place: Place::Device,
        rows: Rows { fixed: 0, each: 1 },
        columns,
        copies: 1,
        life,
    }
}

const fn host(name: &'static str, columns: &'static [Column], copies: u64, life: Life) -> Buffer {
    Buffer {
        place: Place::Pageable,
        copies,
        ..device(name, Purpose::Transfer, columns, life)
    }
}

const fn once(buffer: Buffer, rows: u64) -> Buffer {
    Buffer {
        rows: Rows {
            fixed: rows,
            each: 0,
        },
        ..buffer
    }
}

/// Describe every reservation for `rows` units, with or without a reader.
///
/// A reader keeps the old revision alive while its rows are copied, one phase
/// longer than the step needs it, and adds its own queue. The reply exists
/// twice in RAM, in the worker that sends it and in the supervisor.
#[must_use]
pub fn plan(reader: bool) -> Plan {
    const WORD: [Column; 1] = [Column::of::<u32>("word")];
    const ROW: [Column; 1] = [Column::of::<u32>("row")];
    const MIXED: [Column; 1] = [Column::of::<u64>("mixed")];
    const READING: [Column; 1] = [Column::of::<u64>("reading")];
    let retained = if reader { PUBLISH } else { STEP };
    let copies = u64::from(reader);
    let root = device("root", Purpose::Transfer, &WORD, during(UPLOAD, DOWNLOAD));
    let queue = device("queue", Purpose::Reader, &FACT, during(STEP, DOWNLOAD));
    let last = during(DOWNLOAD, DOWNLOAD);
    Plan {
        phases: &PHASES,
        buffers: vec![
            once(root, ROOT_WORDS),
            device(
                "published",
                Purpose::Published,
                &FACT,
                during(UPLOAD, retained),
            ),
            device("index", Purpose::Index, &ROW, during(LOOKUP, STEP)),
            device("next", Purpose::Next, &FACT, during(STEP, DOWNLOAD)),
            device("scratch", Purpose::Scratch, &MIXED, during(STEP, STEP)),
            Buffer { copies, ..queue },
            host("staging", &FACT, 1, during(UPLOAD, UPLOAD)),
            once(host("reply.readings", &READING, 2, last), READINGS),
            host("reply.next", &FACT, 2, last),
            host("reply.queue", &FACT, 2 * copies, last),
        ],
        grain: GRAIN,
    }
}

/// Words of the root record shared with the kernel.
pub const ROOT_WORDS: u64 = 28;

/// Size in bytes of each admission unit in the arena trial.
pub const PAGE: u64 = GRAIN.device;

/// Fixed one-row diagnostic. The transfer root, two revisions with their
/// lookup index, and phase workspace occupy one whole page each. The reply
/// includes a full readback of the temporary page and the occupancy ledger.
#[must_use]
pub fn arena_plan(ledger_words: u64) -> Plan {
    const BYTE: [Column; 1] = [Column::of::<u8>("byte")];
    const WORD: [Column; 1] = [Column::of::<u64>("word")];
    let all = during(UPLOAD, DOWNLOAD);
    let last = during(DOWNLOAD, DOWNLOAD);
    let page = |name, purpose| once(device(name, purpose, &BYTE, all), PAGE);
    Plan {
        phases: &["upload", "index", "warm", "step", "download"],
        grain: GRAIN,
        buffers: vec![
            page("transfer", Purpose::Transfer),
            page("persistent", Purpose::Published),
            page("temporary", Purpose::Scratch),
            host("staging", &FACT, 1, during(UPLOAD, UPLOAD)),
            once(host("readings", &WORD, 2, last), READINGS),
            host("next", &FACT, 2, last),
            once(host("temporary.copy", &BYTE, 2, last), PAGE),
            once(host("ledger", &WORD, 2, last), ledger_words),
            // Two observation slots and a dedicated confirmation channel.
            Buffer {
                place: Place::Pinned,
                ..once(host("ring", &BYTE, 3, last), GRAIN.host)
            },
        ],
    }
}

/// One 256-byte publication frame remains on the device for the entire trial.
/// The worker and supervisor each hold a reply including the trace. Decoding
/// additionally needs one contiguous set of frames without the trace, and
/// formatting reserves room for the longest possible line per observation.
#[must_use]
pub fn publication_plan(steps: u64) -> Plan {
    const FRAME: [Column; 1] = [Column::of::<[u32; 64]>("frame")];
    const LINE: [Column; 1] = [Column::of::<[u8; crate::publication::REPORT_LINE]>("line")];
    const WORD: [Column; 1] = [Column::of::<u32>("word")];
    let all = during(0, 0);
    // An unrepresentable extent must exceed the row index bound at pricing.
    let words = steps.saturating_mul(64).saturating_add(2 * READINGS);
    Plan {
        phases: &["publication"],
        grain: GRAIN,
        buffers: vec![
            once(device("publication", Purpose::Published, &FRAME, all), 1),
            once(host("staging", &FRAME, 1, all), 1),
            once(host("reply", &WORD, 2, all), words),
            once(host("decoded", &FRAME, 1, all), steps),
            once(host("report", &LINE, 1, all), steps),
        ],
    }
}

/// A single HCQ6 page remains live through COUNT and EMIT. Each of the two
/// reply copies includes the readings and both complete 512-byte readbacks,
/// even when a refusal can return early after COUNT.
#[must_use]
pub fn capacity_plan() -> Plan {
    const FRAME: [Column; 1] = [Column::of::<[u32; 128]>("frame")];
    const WORD: [Column; 1] = [Column::of::<u32>("word")];
    let all = during(0, 1);
    Plan {
        phases: &["count", "emit"],
        grain: GRAIN,
        buffers: vec![
            once(device("capacity", Purpose::Scratch, &FRAME, all), 1),
            once(host("staging", &FRAME, 1, all), 1),
            once(host("reply", &WORD, 2, all), 2 * READINGS + 2 * 128),
        ],
    }
}
