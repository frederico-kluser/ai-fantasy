//! Admission and report of the memory probe, with a scripted supervisor.

use super::*;
use crate::challenge;
use crate::tests::Fake;
use hermeneutic_driver::capacity::{Available, GIB, Pressure};
use hermeneutic_driver::device::image::Image;
use hermeneutic_driver::device::probe::{Difference, Progress};
use hermeneutic_memory::Limit;

fn request(rows: u64) -> Request {
    Request {
        rows,
        block: 64,
        mode: Mode::Buffers { reader: false },
    }
}

fn words(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

#[test]
fn given_one_row_over_the_ceiling_when_admitting_then_no_worker_starts_and_the_shortage_is_named() {
    let mut host = Fake::default();
    let refused = admit(&mut Lab::steps(5), &mut host, request(381_301));

    // Two revisions of 6 MiB, an index and a root of 2 MiB each and a scratch
    // column of 4 MiB leave no room for the next page.
    let shortage = Refusal {
        phase: "step",
        limit: Limit::Buffers,
        needed: 20 * MIB,
        room: 16 * MIB,
    };
    assert_eq!(refused, Err(Rejection::Budget(vec![shortage], 381_300)));
    assert_eq!(host.starts, 0);
}

#[test]
fn given_the_largest_profile_when_admitting_then_the_context_and_the_buffers_are_charged() {
    let mut host = Fake::default();
    let mut lab = Lab::steps(5);

    let probe = admit(&mut lab, &mut host, request(381_300)).unwrap();

    assert_eq!(probe, Probe::new(381_300, 64, false).unwrap());
    // Two replies of 104 + 4,194,304 bytes: 1 and 1,024 pages in each process.
    let replies = 2 * (1 + 1024) * 4096;
    assert_eq!(
        lab.peak,
        Footprint {
            rss: 512 * MIB + replies,
            pinned: 0,
            device: 528 * MIB,
            buffers: 16 * MIB,
            disk: MIB,
        }
    );
    assert_eq!(host.starts, 0);
}

#[test]
fn given_an_adapter_without_headroom_when_admitting_then_not_even_the_context_starts() {
    let mut host = Fake::with_free_device(2 * GIB);
    let refused = admit(&mut Lab::steps(5), &mut host, request(1));

    let shortage = Refusal {
        phase: "step",
        limit: Limit::Headroom,
        needed: 522 * MIB,
        room: 0,
    };
    assert_eq!(refused, Err(Rejection::Budget(vec![shortage], 0)));
    assert_eq!(host.starts, 0);
}

#[test]
fn given_the_last_byte_of_headroom_when_it_is_missing_then_the_same_request_is_refused() {
    let needed = 522 * MIB;
    let admitted = |free| {
        let mut host = Fake::with_free_device(free);
        admit(&mut Lab::steps(5), &mut host, request(1)).is_ok()
    };

    assert!(admitted(2 * GIB + needed));
    assert!(!admitted(2 * GIB + needed - 1));
}

#[test]
fn given_dimensions_beyond_the_type_when_admitting_then_the_largest_profile_is_still_shown() {
    let refused = admit(&mut Lab::steps(5), &mut Fake::default(), request(u64::MAX));
    let index = admit(&mut Lab::steps(5), &mut Fake::default(), request(1 << 33));

    use hermeneutic_memory::Invalid::{Index, Overflow};
    assert!(matches!(
        refused,
        Err(Rejection::Size(Index | Overflow, 381_300))
    ));
    assert_eq!(index, Err(Rejection::Size(Index, 381_300)));
}

#[test]
fn given_a_group_already_running_when_its_reading_is_charged_then_each_byte_counts_once() {
    let sample = Sample {
        at_us: 1,
        free: Available {
            ram: 15 * GIB,
            device: 6100 * MIB,
            disk: 20 * GIB,
        },
        used: Footprint {
            rss: 100 * MIB,
            pinned: 30 * MIB,
            device: 400 * MIB,
            ..Footprint::default()
        },
        pressure: Pressure::default(),
    };

    // The resident bytes already include the pinned ones.
    let used = Cost {
        device: 400 * MIB,
        pinned: 30 * MIB,
        pageable: 70 * MIB,
    };
    let reading = Reading {
        used,
        device: 6100 * MIB,
        ram: 15 * GIB,
    };
    assert_eq!(budget(sample).reading, reading);
}

#[test]
fn given_a_lost_sensor_when_admitting_then_nothing_is_priced_from_a_guess() {
    let mut host = Fake::without_reading_at(100_000);
    let refused = admit(&mut Lab::steps(5), &mut host, request(1));

    assert_eq!(refused, Err(Rejection::Reading(Failure::Admission)));
    assert_eq!(host.starts, 0);
}

#[test]
fn given_malformed_arguments_when_parsing_then_no_other_geometry_is_run() {
    let parsed = |args: &[&str]| parse(&words(args));

    assert_eq!(parsed(&["5", "64"]), Ok(request(5)));
    assert_eq!(
        parsed(&["5", "64", "--reader"]).unwrap().mode,
        Mode::Buffers { reader: true }
    );
    assert_eq!(parsed(&["0", "64"]), Err(Invalid::Count));
    assert_eq!(parsed(&["5", "32"]), Err(Invalid::Block));
    for wrong in [
        &["5"][..],
        &["+5", "64"],
        &["5", "64", "--x"],
        &["5", "64", "9", "9"],
    ] {
        assert_eq!(parsed(wrong), Err(Invalid::Command));
    }
}

#[test]
fn given_a_refusal_when_printed_then_the_cause_and_the_largest_profile_are_readable() {
    let refused = admit(&mut Lab::steps(5), &mut Fake::default(), request(381_301));

    assert_eq!(
        refused.unwrap_err().to_string(),
        "lote recusado, a fase step pede 20971520 bytes e o teto Buffers aceita 16777216, \
         faltam 4194304 — Solução: o maior perfil admissível tem 381300 linhas"
    );
}

// Free memory of each phase for 5 rows without a reader, then the rows.
fn proof(probe: Probe, free: [u64; 5]) -> Receipt {
    let before = 6 * GIB;
    let mut readings = vec![before];
    readings.extend(free);
    readings.extend([7, 8, 9, 10, 11, 12]);
    readings.push(before);
    let mut bytes: Vec<u8> = readings.iter().flat_map(|w| w.to_le_bytes()).collect();
    bytes.resize(Job::Memory(probe).size(), 0);
    Receipt {
        context_free: 6 * GIB + 1,
        module_free: 6 * GIB,
        bytes,
        progress: Progress {
            program: hermeneutic_driver::device::probe::ProgramTime {
                launches: 2,
                gpu_ns: 20,
                wall_us: 20,
            },
            created: 63,
            closed: 63,
            free: before,
            submitted: true,
            confirmed: true,
            gpu_ns: 10,
            wall_us: 10,
            ..Progress::default()
        },
    }
}

fn emit(free: [u64; 5]) -> (Result<(), challenge::Rejection>, String) {
    let probe = Probe::new(5, 64, false).unwrap();
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels/probe/reviewed");
    let image = Image::open_for(&root, "memory").unwrap();
    let mut out = Vec::new();
    let verdict = Challenge::new(Job::Memory(probe)).emit(image, proof(probe, free), &mut out);
    (verdict, String::from_utf8(out).unwrap())
}

#[test]
fn given_a_peak_above_its_price_when_reporting_then_the_readings_come_before_the_refusal() {
    let spent = [4, 6, 11, 4, 4].map(|mib| 6 * GIB - mib * MIB);
    let (verdict, text) = emit(spent);

    assert_eq!(
        verdict,
        Err(challenge::Rejection::Original(Difference::Peak(2)))
    );
    assert!(text.contains("observed=step device=11534336 predicted=10485760 free=6430916608"));
    assert!(text.contains("baseline free=6442450944 released=6442450944 rss=7 context_free="));
    assert!(!text.contains("load=ok"));
}

#[test]
fn given_a_peak_inside_its_price_when_the_rows_differ_then_the_first_field_is_reported() {
    let spent = [4, 6, 10, 4, 4].map(|mib| 6 * GIB - mib * MIB);
    let (verdict, text) = emit(spent);

    // The first tag follows the thirteen readings.
    assert_eq!(
        verdict,
        Err(challenge::Rejection::Original(Difference::Field(104)))
    );
    assert!(text.contains("observed=download device=4194304 predicted=4194304"));
    assert!(text.contains("rss=12\n"));
}

#[test]
fn given_arena_mode_when_parsing_then_only_one_row_without_a_reader_is_valid() {
    let parsed = |args: &[&str]| parse(&words(args));
    assert!(parsed(&["1", "64", "--arenas"]).is_ok());
    assert!(parsed(&["1", "128", "--arenas"]).is_ok());
    assert!(parsed(&["1", "256", "--arenas"]).is_ok());
    assert_eq!(parsed(&["0", "64", "--arenas"]), Err(Invalid::Count));
    assert_eq!(parsed(&["2", "64", "--arenas"]), Err(Invalid::Count));
    assert_eq!(parsed(&["1", "63", "--arenas"]), Err(Invalid::Block));
    assert_eq!(
        parsed(&["1", "64", "--arenas", "--reader"]),
        Err(Invalid::Command)
    );
}

#[test]
fn given_three_arenas_when_admitted_then_the_peak_includes_all_pages_and_the_context() {
    let request = parse(&words(&["1", "128", "--arenas"])).unwrap();
    let mut lab = Lab::steps(5);
    let mut host = Fake::with_free_device(2 * GIB + 518 * MIB);
    let probe = admit(&mut lab, &mut host, request).unwrap();

    assert_eq!(Job::Memory(probe).block(), 128);
    assert_eq!(lab.peak.device, 518 * MIB);
    assert_eq!(lab.peak.buffers, 6 * MIB);
    assert_eq!(host.starts, 0);
}

#[test]
fn given_one_byte_too_little_when_admitting_arenas_then_no_worker_starts() {
    let request = parse(&words(&["1", "64", "--arenas"])).unwrap();
    let mut host = Fake::with_free_device(2 * GIB + 518 * MIB - 1);
    let refused = admit(&mut Lab::steps(5), &mut host, request);

    let shortage = Refusal {
        phase: "upload",
        limit: Limit::Headroom,
        needed: 518 * MIB,
        room: 518 * MIB - 1,
    };
    assert_eq!(refused, Err(Rejection::Budget(vec![shortage], 0)));
    assert_eq!(host.starts, 0);
}

#[test]
fn given_an_arena_reply_when_reporting_then_the_allocation_counters_precede_the_verdict() {
    let request = parse(&words(&["1", "64", "--arenas"])).unwrap();
    let probe = admit(&mut Lab::steps(5), &mut Fake::default(), request).unwrap();
    let receipt = proof(probe, [6 * GIB - 6 * MIB; 5]);
    let mut out = Vec::new();
    table(&mut out, probe, &receipt).unwrap();

    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.matches("predicted=6291456 ").count(), 5);
    assert!(text.contains("allocations_before="));
}

#[test]
fn given_a_ring_when_all_data_slots_are_needed_then_the_supervisor_also_charges_control() {
    let request = parse(&words(&["1", "64", "--arenas"])).unwrap();
    let mut lab = Lab::steps(5);
    admit(&mut lab, &mut Fake::default(), request).unwrap();
    assert_eq!(lab.peak.pinned, 12_288);
}

#[test]
fn given_publication_mode_when_parsing_then_require_exactly_one_row_and_one_mode() {
    let parsed = |args: &[&str]| parse(&words(args));
    assert!(parsed(&["1", "64", "--publication"]).is_ok());
    assert!(parsed(&["1", "128", "--publication"]).is_ok());
    assert!(parsed(&["1", "256", "--publication"]).is_ok());
    assert_eq!(parsed(&["0", "64", "--publication"]), Err(Invalid::Count));
    assert_eq!(parsed(&["2", "64", "--publication"]), Err(Invalid::Count));
    assert_eq!(parsed(&["1", "32", "--publication"]), Err(Invalid::Block));
    assert_eq!(
        parsed(&["1", "64", "--reader", "--publication"]),
        Err(Invalid::Command)
    );
    assert_eq!(
        parsed(&["1", "64", "--publication", "--arenas"]),
        Err(Invalid::Command)
    );
}

#[test]
fn given_publication_when_admitted_then_the_exact_page_and_reply_costs_are_reserved() {
    let request = parse(&words(&["1", "128", "--publication"])).unwrap();
    let mut lab = Lab::steps(1);
    let mut host = Fake::with_free_device(2 * GIB + 514 * MIB);
    let probe = admit(&mut lab, &mut host, request).unwrap();
    assert_eq!(Job::Memory(probe).permits(), 1);
    assert_eq!(lab.peak.device, 514 * MIB);
    assert_eq!(lab.peak.buffers, 2 * MIB);
    assert_eq!(lab.peak.rss, 512 * MIB + 110_592);
    assert_eq!(lab.peak.pinned, 0);
    assert_eq!(host.starts, 0);
}

#[test]
fn given_publication_when_one_byte_short_then_refuse_before_loading_the_module() {
    let request = parse(&words(&["1", "256", "--publication"])).unwrap();
    let mut host = Fake::with_free_device(2 * GIB + 514 * MIB - 1);
    let shortage = Refusal {
        phase: "publication",
        limit: Limit::Headroom,
        needed: 514 * MIB,
        room: 514 * MIB - 1,
    };
    assert_eq!(
        admit(&mut Lab::steps(1), &mut host, request),
        Err(Rejection::Budget(vec![shortage], 0))
    );
    assert_eq!(host.starts, 0);
}

#[test]
fn given_capacity_when_parsing_then_require_a_single_row_and_a_complete_fixed_case() {
    let parse_case = |args: &[&str]| parse(&words(args));
    assert!(parse_case(&["1", "64", "--capacity", "63", "64", "0"]).is_ok());
    assert!(parse_case(&["1", "128", "--capacity", "64", "64", "6"]).is_ok());
    assert!(parse_case(&["1", "256", "--capacity", "65", "64", "0"]).is_ok());
    assert!(parse_case(&["1", "64", "--capacity", "65", "65", "0"]).is_ok());
    assert!(parse_case(&["1", "64", "--capacity", "65", "64", "1"]).is_err());
    assert!(parse_case(&["1", "64", "--capacity", "64", "64", "7"]).is_err());
    assert!(parse_case(&["1", "64", "--capacity", "66", "64", "0"]).is_err());
    assert!(parse_case(&["2", "64", "--capacity", "64", "64", "0"]).is_err());
    assert!(parse_case(&["1", "64", "--capacity", "64", "64"]).is_err());
    assert!(parse_case(&["1", "64", "--capacity", "64", "64", "0", "--reader"]).is_err());
}

#[test]
fn given_capacity_when_priced_then_admit_one_page_only_with_its_physical_margin() {
    let request = parse(&words(&["1", "128", "--capacity", "65", "64", "0"])).unwrap();
    let mut lab = Lab::steps(2);
    let mut host = Fake::with_free_device(2 * GIB + 514 * MIB);
    let probe = admit(&mut lab, &mut host, request).unwrap();
    assert_eq!(Job::Memory(probe).permits(), 2);
    assert_eq!(lab.peak.device, 514 * MIB);
    assert_eq!(lab.peak.buffers, 2 * MIB);
    assert_eq!(lab.peak.rss, 512 * MIB + 12_288);
    assert_eq!(host.starts, 0);
}

#[test]
fn given_capacity_when_the_physical_margin_is_one_byte_short_then_refuse_before_launch() {
    let request = parse(&words(&["1", "128", "--capacity", "65", "64", "0"])).unwrap();
    let mut lab = Lab::steps(2);
    let mut short = Fake::with_free_device(2 * GIB + 514 * MIB - 1);
    assert!(matches!(
        admit(&mut lab, &mut short, request),
        Err(Rejection::Budget(_, 0))
    ));
    assert_eq!(short.starts, 0);
}

#[test]
fn given_pressure_when_parsing_then_the_ordinary_publication_is_a_complete_control() {
    let old = parse(&words(&["1", "64", "--publication"])).unwrap();
    assert_eq!(old.case(), Some(Case::Control));
    assert_eq!(parse_pressure(&words(&["64", "0"])), Ok(old));
    assert_eq!(
        parse_pressure(&words(&["128", "1"])).unwrap().case(),
        Some(Case::Vram)
    );
    assert_eq!(
        parse_pressure(&words(&["256", "2"])).unwrap().case(),
        Some(Case::Frozen)
    );
    assert_eq!(
        parse_pressure(&words(&["64", "3"])).unwrap().case(),
        Some(Case::Ram)
    );
    assert!(parse_pressure(&words(&["64", "4"])).is_err());
    assert!(parse_pressure(&words(&["32", "0"])).is_err());
    assert!(parse_pressure(&words(&["64"])).is_err());
    assert!(parse_pressure(&words(&["64", "0", "--reader"])).is_err());
    assert_eq!(request(1).case(), None);
}
