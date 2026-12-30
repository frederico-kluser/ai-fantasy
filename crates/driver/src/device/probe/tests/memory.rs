//! Plan, record and oracle of the memory probe. No device or driver.

use super::*;
use crate::device::probe::memory::{INDEX, NEXT, PHASES, PUBLISHED, ROOT, SCRATCH, Trace};
use hermeneutic_memory::{Limits, Place, Price};
use hermeneutic_schema::batch::CANARY;
use hermeneutic_schema::memory::{self as wire, Operation};

fn probe(rows: u32, reader: bool) -> Probe {
    Probe::new(rows, 64, reader).unwrap()
}

fn price(rows: u32, reader: bool) -> Price {
    probe(rows, reader).price().unwrap()
}

#[test]
fn given_the_ceiling_of_the_probe_when_one_row_is_added_then_the_job_cannot_exist() {
    for (reader, largest) in [(false, 381_300), (true, 190_649)] {
        assert!(price(largest, reader).peak().device <= Limits::PROBE.buffers);
        assert_eq!(Probe::new(largest + 1, 64, reader), Err(Invalid::Count));
    }
}

#[test]
fn given_no_rows_or_an_unknown_block_when_planned_then_nothing_is_priced() {
    assert_eq!(Probe::new(0, 64, false), Err(Invalid::Count));
    assert_eq!(Probe::new(u32::MAX, 64, true), Err(Invalid::Count));
    assert_eq!(Probe::new(1, 32, false), Err(Invalid::Block));
}

#[test]
fn given_a_probe_when_sent_to_the_worker_then_the_same_request_is_rebuilt() {
    for job in [probe(4096, false), probe(4096, true)].map(Job::Memory) {
        let mut wire = Vec::new();
        job.send(&mut wire).unwrap();

        assert_eq!(Job::receive(&wire[..]), Ok(job));
    }
    assert_eq!(Job::decode([1, 4, 1, 64, 2]), Err(Invalid::Command));
    assert_eq!(Job::decode([1, 4, 381_301, 64, 0]), Err(Invalid::Count));
}

#[test]
fn given_a_probe_when_scheduled_then_every_phase_asks_for_a_fresh_reading() {
    let job = Job::Memory(probe(65, true));

    assert_eq!((job.image(), job.permits()), ("memory", PHASES.len()));
    assert_eq!((job.grid(), job.block(), job.count()), (2, 64, 65));
    let steps: Vec<_> = (0..job.permits()).map(|i| job.step(i)).collect();
    assert_eq!(steps, PHASES);
}

#[test]
fn given_live_buffers_when_the_record_is_written_then_addresses_follow_the_priced_layout() {
    let words = probe(5, false)
        .record(Operation::Step, |slot| match slot {
            PUBLISHED => 0x1_0000_0000,
            NEXT => 0x2_0000_0000,
            INDEX => 0x3_0000_0000,
            SCRATCH => 0x4_0000_0000,
            _ => 0,
        })
        .unwrap();
    let address = |column: usize| {
        let at = wire::HEADER + 2 * column;
        u64::from(words[at]) | (u64::from(words[at + 1]) << 32)
    };
    let facts = |first: usize| [address(first), address(first + 1), address(first + 2)];

    assert_eq!(words[..6], [wire::MAGIC, wire::VERSION, 2, 5, 64, 0]);
    // Five tags end at 5, the epochs start at 8 and the levels at 48.
    assert_eq!(
        facts(wire::PUBLISHED),
        [0x1_0000_0000, 0x1_0000_0008, 0x1_0000_0030]
    );
    assert_eq!(
        facts(wire::NEXT),
        [0x2_0000_0000, 0x2_0000_0008, 0x2_0000_0030]
    );
    assert_eq!(facts(wire::QUEUE), [0; 3]);
    assert_eq!(address(wire::INDEX), 0x3_0000_0000);
    assert_eq!(address(wire::SCRATCH), 0x4_0000_0000);
}

#[test]
fn given_the_plan_when_the_driver_reserves_then_both_name_the_same_extents() {
    for (rows, reader) in [(1, false), (5, true), (4096, true)] {
        let extents: Vec<_> = price(rows, reader)
            .lines
            .iter()
            .filter(|line| line.buffer.place == Place::Device)
            .map(|line| line.layout.bytes * line.buffer.copies)
            .collect();

        let job = probe(rows, reader);
        let reserved: Vec<_> = (0..extents.len()).map(|i| job.bytes(i) as u64).collect();
        assert_eq!(reserved, extents);
        assert_eq!(Job::Memory(job).frame(), job.bytes(ROOT));
    }
    assert_eq!(probe(1, false).bytes(ROOT), 4 * wire::WORDS);
}

fn reply(probe: Probe) -> Vec<u8> {
    let before = 6 << 30;
    let mut trace = Trace {
        before,
        after: before,
        ..Trace::default()
    };
    let price = probe.price().unwrap();
    for (free, cost) in trace.phases.iter_mut().zip(&price.phases) {
        *free = before - cost.device;
    }
    probe.answer(trace)
}

#[test]
fn given_an_exact_reply_when_verified_then_both_revisions_and_the_readings_pass() {
    for probe in [probe(1, false), probe(65, true), probe(190_649, true)] {
        assert_eq!(probe.verify(&reply(probe)), Ok(()));
    }
}

#[test]
fn given_any_changed_byte_when_verified_then_no_reply_passes() {
    let probe = probe(5, true);
    let clean = reply(probe);
    let rejected = (Trace::BYTES..clean.len())
        .filter(|&at| {
            let mut changed = clean.clone();
            changed[at] ^= 1;
            probe.verify(&changed).is_err()
        })
        .count();

    // Two revisions of 58 bytes, each padded with 3 and 6 to 64.
    assert_eq!(rejected, 2 * 64);
    assert_eq!(probe.verify(&clean[1..]), Err(Difference::Size));
}

fn move_word(bytes: &mut [u8], word: usize, change: i64) {
    let slot = &mut bytes.as_chunks_mut::<8>().0[word];
    *slot = u64::from_le_bytes(*slot)
        .wrapping_add_signed(change)
        .to_le_bytes();
}

#[test]
fn given_one_byte_over_the_price_when_verified_then_the_phase_is_named() {
    let probe = probe(5, true);
    for phase in 0..PHASES.len() {
        let mut bytes = reply(probe);
        move_word(&mut bytes, 1 + phase, -1);

        assert_eq!(probe.verify(&bytes), Err(Difference::Peak(phase)));
    }
}

#[test]
fn given_a_baseline_that_moved_up_when_verified_then_the_peak_is_inconclusive() {
    let probe = probe(5, false);
    let last = Trace::BYTES / 8 - 1;
    let mut bytes = reply(probe);
    move_word(&mut bytes, last, 1);
    assert_eq!(probe.verify(&bytes), Err(Difference::Baseline));

    // Bytes kept by the driver are reported and never hide a cost.
    let mut bytes = reply(probe);
    move_word(&mut bytes, last, -4096);
    assert_eq!(probe.verify(&bytes), Ok(()));
    let trace = probe.trace(&bytes);
    assert_eq!(trace.before - trace.after, 4096);
}

#[test]
fn given_untouched_buffers_when_compared_then_no_expected_field_equals_the_fill() {
    // Report the first field of every row whose expected value is the fill.
    for (rows, block) in [(1, 64), (4096, 128), (190_649, 256)] {
        let probe = Probe::new(rows, block, true).unwrap();
        let bytes = &reply(probe)[Trace::BYTES..];
        let extent = probe.bytes(NEXT);
        let epochs = (rows as usize).next_multiple_of(8);
        let fill = |at: usize, width: usize| bytes[at..at + width].iter().all(|b| *b == CANARY);
        let hidden = (0..rows as usize)
            .flat_map(|i| {
                [
                    (i, 1),
                    (epochs + 8 * i, 8),
                    (epochs + 8 * rows as usize + 2 * i, 2),
                ]
            })
            .filter(|&(at, width)| fill(at, width) || fill(extent + at, width))
            .count();

        assert_eq!(hidden, 0, "{rows} {block}");
    }
}

#[test]
fn given_another_geometry_when_compared_then_the_physical_owner_is_noticed() {
    let bytes = reply(probe(1000, false));

    let other = Probe::new(1000, 128, false).unwrap();
    // The first epoch, after the 1,000 tags, carries the block width.
    let first = Trace::BYTES + 1000;
    assert_eq!(other.verify(&bytes), Err(Difference::Field(first)));
}

#[test]
fn given_a_missing_launch_when_the_bytes_look_right_then_the_job_is_rejected() {
    let job = Job::Memory(probe(33, true));
    // Times that two launches could also add up to, so only the count differs.
    let complete = Progress {
        program: ProgramTime {
            launches: 3,
            gpu_ns: 20,
            wall_us: 20,
        },
        free: 6 << 30,
        submitted: true,
        confirmed: true,
        gpu_ns: 10,
        wall_us: 10,
        created: 63,
        closed: 63,
        ..Progress::default()
    };
    let mut short = complete;
    short.program.launches = 2;
    let bytes = reply(probe(33, true));

    assert_eq!(job.verify(&bytes, &complete), Ok(()));
    assert_eq!(job.verify(&bytes, &short), Err(Difference::Completion));
}

#[test]
fn given_an_arena_request_when_priced_then_all_three_pages_survive_every_phase() {
    let arena = Probe::arenas(64).unwrap();
    let job = Job::Memory(arena);
    let mut wire = Vec::new();
    job.send(&mut wire).unwrap();
    assert_eq!(Job::receive(&wire[..]), Ok(job));
    assert_eq!(
        arena
            .price()
            .unwrap()
            .phases
            .iter()
            .map(|p| p.device)
            .collect::<Vec<_>>(),
        [6 << 20; 5]
    );
    assert_eq!(arena.launches(), 10_002);
    assert_eq!(Probe::arenas(32), Err(Invalid::Block));
    assert_eq!(Job::decode([1, 5, 2, 64, 0]), Err(Invalid::Command));
}

#[test]
fn given_a_full_page_when_verified_then_padding_and_allocation_counts_are_checked() {
    let arena = Probe::arenas(128).unwrap();
    let mut bytes = reply(arena);
    assert_eq!(arena.verify(&bytes), Ok(()));
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    assert!(arena.verify(&bytes).is_err());
    bytes[last] ^= 1;
    bytes[128 + 1] ^= 1;
    assert_eq!(arena.verify(&bytes), Err(Difference::Gap(129)));
    bytes[128 + 1] ^= 1;
    bytes[last - 8] ^= 1;
    assert_eq!(arena.verify(&bytes), Err(Difference::Completion));
}

#[test]
fn given_an_arena_history_when_a_generation_is_changed_then_the_reply_is_rejected() {
    let arena = Probe::arenas(128).unwrap();
    let mut bytes = reply(arena);
    let first_generation = bytes.len() - 6 * 8;
    bytes[first_generation] ^= 1;
    assert_eq!(arena.verify(&bytes), Err(Difference::Completion));
}

#[test]
fn given_the_last_arena_replacement_when_any_of_its_edges_change_then_the_byte_is_named() {
    let arena = Probe::arenas(256).unwrap();
    let mut bytes = reply(arena);
    let scratch = Trace::BYTES + arena.bytes(NEXT) + 776;
    for i in scratch - 1..=scratch + 8 {
        bytes[i] ^= 1;
        assert_eq!(arena.verify(&bytes), Err(Difference::Gap(i)));
        bytes[i] ^= 1;
    }
}

#[test]
fn given_an_arena_base_near_the_limit_when_forming_columns_then_no_record_is_produced() {
    let probe = Probe::arenas(128).unwrap();
    assert!(probe.record(Operation::Step, |_| u64::MAX - 16).is_err());
}

// One 24-byte next row and the whole workspace precede the transfer receipt.
const TRANSFER: usize = Trace::BYTES + 24 + (2 << 20);
const SAMPLES: usize = TRANSFER + 12 * 8;

#[test]
fn given_ring_events_when_serialized_then_observations_keep_their_own_revision() {
    for width in [64, 128, 256] {
        let arena = Probe::arenas(width).unwrap();
        let bytes = reply(arena);
        assert_eq!(bytes.len(), TRANSFER + 40 * 8);
        assert_eq!(arena.verify(&bytes), Ok(()));
        assert_eq!(bytes[SAMPLES..SAMPLES + 16], arena.input()[..16]);
        assert_eq!(
            bytes[SAMPLES + 16..SAMPLES + 32],
            bytes[Trace::BYTES..Trace::BYTES + 16]
        );
    }
}

#[test]
fn given_ring_events_when_any_control_byte_changes_then_the_evidence_is_rejected() {
    let arena = Probe::arenas(64).unwrap();
    let mut bytes = reply(arena);
    for at in TRANSFER..SAMPLES {
        bytes[at] ^= 1;
        assert_eq!(arena.verify(&bytes), Err(Difference::Completion));
        bytes[at] ^= 1;
    }
}

#[test]
fn given_ring_events_when_any_revision_byte_changes_then_the_offset_is_reported() {
    let arena = Probe::arenas(128).unwrap();
    let mut bytes = reply(arena);
    for at in SAMPLES..SAMPLES + 32 {
        bytes[at] ^= 1;
        assert_eq!(arena.verify(&bytes), Err(Difference::Field(at)));
        bytes[at] ^= 1;
    }
}

#[test]
fn given_ring_events_when_samples_follow_completion_order_then_the_swap_is_detected() {
    let arena = Probe::arenas(256).unwrap();
    let mut bytes = reply(arena);
    bytes[SAMPLES..SAMPLES + 32].rotate_left(16);
    // The two tag words are identical, the epochs differ.
    assert_eq!(arena.verify(&bytes), Err(Difference::Field(SAMPLES + 8)));
}

#[test]
fn given_ring_events_when_the_width_changes_then_a_stale_second_sample_fails() {
    let arena = Probe::arenas(128).unwrap();
    let mut bytes = reply(arena);
    let other = reply(Probe::arenas(64).unwrap());
    bytes[SAMPLES + 16..SAMPLES + 32].copy_from_slice(&other[SAMPLES + 16..SAMPLES + 32]);
    assert_eq!(arena.verify(&bytes), Err(Difference::Field(SAMPLES + 30)));
}

#[test]
fn given_ring_events_when_reported_then_both_transfer_counts_and_samples_are_visible() {
    let arena = Probe::arenas(64).unwrap();
    let report = arena.arena_report(&reply(arena)).unwrap();
    assert!(report.lines().any(|line| line
        == concat!(
            "ring pinned_bytes=12288 htod_bytes=48 dtoh_bytes=64 observed=42,41 ",
            "slots_held=2 loans_held=3 full_cursor=40 control_acks=1 cancellations=1 ",
            "cancel_returns=1 late_rejected=1 rev41=79d3d3d3d3d3d3d3b979379e157c4a7f ",
            "rev42=79d3d3d3d3d3d3d3e92f37efc6b3c24f"
        )));
}

#[test]
fn given_publication_when_decoding_then_only_the_fixed_script_is_admitted() {
    let job = Job::decode([1, 6, 1, 128, 0]).unwrap();
    assert_eq!((job.count(), job.block(), job.grid()), (1, 128, 1));
    assert_eq!(job.entry(), c"hc_memory_v1");
    assert_eq!(job.image(), "memory");
    assert_eq!((job.permits(), job.step(0)), (1, "publication"));
    assert_eq!((job.frame(), job.payload_size()), (256, 0));
    let mut bytes = Vec::new();
    job.send(&mut bytes).unwrap();
    assert_eq!(Job::receive(&*bytes), Ok(job));
    assert!(Job::decode([1, 6, 2, 128, 0]).is_err());
    assert!(Job::decode([1, 6, 1, 32, 0]).is_err());
    assert!(Job::decode([1, 6, 1, 128, 1]).is_err());
}

#[test]
fn given_capacity_when_decoding_then_only_the_reviewed_sizes_and_controls_are_valid() {
    let job = Job::decode([1, 7, 1, 128, 0x4040]).unwrap();
    assert_eq!((job.count(), job.grid(), job.block()), (1, 1, 128));
    assert_eq!((job.frame(), job.size(), job.permits()), (512, 1128, 2));
    assert_eq!([job.step(0), job.step(1)], ["count", "emit"]);
    assert_eq!((job.entry(), job.image()), (c"hc_memory_v1", "memory"));
    let mut packet = Vec::new();
    job.send(&mut packet).unwrap();
    assert_eq!(Job::receive(packet.as_slice()), Ok(job));
    assert_eq!(Job::decode([1, 7, 1, 64, 0x4041]).unwrap().size(), 616);
    assert!(Job::decode([1, 7, 1, 256, 0x4141]).is_ok());
    assert!(Job::decode([1, 7, 2, 128, 0x4040]).is_err());
    assert!(Job::decode([1, 7, 1, 32, 0x4040]).is_err());
    assert!(Job::decode([1, 7, 1, 128, 0x4140]).is_err());
    assert!(Job::decode([1, 7, 1, 128, 0x01403f]).is_err());
    assert!(Job::decode([1, 7, 1, 128, 0x074040]).is_err());
    assert!(Job::decode([1, 7, 1, 128, 0x01004040]).is_err());
}
