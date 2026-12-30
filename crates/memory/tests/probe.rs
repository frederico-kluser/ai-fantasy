//! Hand-computed peaks of the probe that will be measured on the device.

use hermeneutic_memory::probe::{INDEX, NEXT, PHASES, PUBLISHED, QUEUE, ROOT, SCRATCH, plan};
use hermeneutic_memory::{Budget, Cost, Limits, MIB, Place, Purpose, Reading};

fn device(rows: u64, reader: bool) -> Vec<u64> {
    let price = plan(reader).price(rows).unwrap();
    price.phases.iter().map(|c| c.device / MIB).collect()
}

fn resident(rows: u64, reader: bool) -> Vec<u64> {
    let price = plan(reader).price(rows).unwrap();
    price.phases.iter().map(|c| c.rss() / 4096).collect()
}

fn idle() -> Budget {
    Budget {
        limits: Limits::PROBE,
        context: Cost::default(),
        reading: Reading {
            used: Cost::default(),
            device: 6100 * MIB,
            ram: 32 << 30,
        },
    }
}

#[test]
fn given_no_reader_when_priced_then_the_old_revision_ends_with_the_step() {
    // root, published | + index | + next, scratch | root, next | root, next
    assert_eq!(device(1, false), [4, 6, 10, 4, 4]);
}

#[test]
fn given_a_reader_when_priced_then_the_old_revision_and_the_queue_are_charged_until_the_copy_ends()
{
    // root, published | + index | + next, scratch, queue
    // | root, published, next, queue | root, next, queue
    assert_eq!(device(1, true), [4, 6, 12, 8, 6]);
}

#[test]
fn given_two_processes_when_downloading_then_each_reply_is_charged_twice_in_ram() {
    // 1,000 rows take 11,000 bytes, three pages. The readings take one more.
    assert_eq!(resident(1000, false), [3, 0, 0, 0, 2 * (1 + 3)]);
    assert_eq!(resident(1000, true), [3, 0, 0, 0, 2 * (1 + 3 + 3)]);
}

#[test]
fn given_16_mib_of_buffers_when_searching_then_one_more_row_would_cross_a_driver_page() {
    // Without a reader the two revisions fill 4 MiB each.
    // 381,304 + 3,050,400 + 762,600 = 4,194,304 bytes.
    assert_eq!(idle().largest(&plan(false)), Some(381_300));
    // With a reader three copies must fit 2 MiB each.
    // 190,656 + 1,525,192 + 381,298 + 6 = 2,097,152 bytes.
    assert_eq!(idle().largest(&plan(true)), Some(190_649));
}

#[test]
fn given_the_positions_when_the_driver_uses_them_then_each_one_names_its_buffer() {
    let plan = plan(true);
    let names = [ROOT, PUBLISHED, INDEX, NEXT, SCRATCH, QUEUE].map(|at| plan.buffers[at].name);

    assert_eq!(
        names,
        ["root", "published", "index", "next", "scratch", "queue"]
    );
    assert!(plan.buffers[..6].iter().all(|b| b.place == Place::Device));
    assert!(plan.buffers[6..].iter().all(|b| b.place == Place::Pageable));
}

#[test]
fn given_the_purposes_of_the_sheet_when_the_reader_is_present_then_all_of_them_are_priced() {
    let plan = plan(true);
    let found = |purpose| {
        plan.buffers
            .iter()
            .any(|b| b.purpose == purpose && b.copies > 0)
    };

    for purpose in [
        Purpose::Index,
        Purpose::Published,
        Purpose::Next,
        Purpose::Scratch,
        Purpose::Reader,
        Purpose::Transfer,
    ] {
        assert!(found(purpose), "{purpose:?}");
    }
    assert_eq!(plan.phases, PHASES);
}

#[test]
fn given_an_arena_transfer_ring_when_priced_then_download_charges_two_slots_and_control() {
    let plan = hermeneutic_memory::probe::arena_plan(40);
    let price = plan.price(1).unwrap();
    let pinned: Vec<_> = price.phases.iter().map(|cost| cost.pinned).collect();
    assert_eq!(pinned, [0, 0, 0, 0, 3 * 4096]);
    assert_eq!(price.peak().rss(), 2 * (3 * 4096 + 2 * MIB) + 3 * 4096);
}

#[test]
fn given_one_publication_session_when_pricing_then_each_response_and_its_header_are_charged() {
    let plan = hermeneutic_memory::probe::publication_plan(64);
    let price = plan.price(1).unwrap();
    assert_eq!(price.names, ["publication"]);
    assert_eq!(price.peak().device, 2 * MIB);
    assert_eq!(price.peak().rss(), 110_592);
    assert_eq!(price.peak().pinned, 0);
    assert_eq!(price.lines[0].layout.bytes, 256);
    assert_eq!(price.lines[2].buffer.copies, 2);
    assert_eq!(price.lines[2].layout.bytes, 16_488);
    assert_eq!(price.lines[3].layout.bytes, 16_384);
    assert_eq!(price.lines[4].layout.bytes, 49_152);
}

#[test]
fn given_a_publication_length_that_cannot_fit_when_pricing_then_no_small_allocation_is_authorized()
{
    let plan = hermeneutic_memory::probe::publication_plan(u64::MAX);
    assert!(plan.price(1).is_err());
}

#[test]
fn given_two_capacity_phases_when_pricing_then_reserve_one_page_and_the_entire_reply() {
    let price = hermeneutic_memory::probe::capacity_plan().price(1).unwrap();
    assert_eq!(price.names, ["count", "emit"]);
    assert_eq!(price.phases[0], price.phases[1]);
    assert_eq!(price.peak().device, 2 * MIB);
    assert_eq!(price.peak().rss(), 12_288);
    assert_eq!(price.peak().pinned, 0);
    assert_eq!(price.lines[0].layout.bytes, 512);
    assert_eq!(price.lines[2].buffer.copies, 2);
    assert_eq!(price.lines[2].layout.bytes, 1_128);
}
