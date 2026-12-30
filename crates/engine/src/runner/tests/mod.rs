use super::*;
use crate::driver::device::probe::Progress;
use hermeneutic_schema::batch::{CANARY, DONE, FENCE};

fn image() -> Image {
    Image::open(Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../kernels/probe/reviewed"
    )))
    .unwrap()
}
fn request() -> Request {
    Request::pack(Mode::Village, &[[7; 24]], 128).unwrap()
}

fn wire(r: &Request) -> Vec<u8> {
    let mut wire = image().digest().as_bytes().to_vec();
    r.job.send(&mut wire).unwrap();
    let mut bytes = vec![0; r.job.size()];
    let tail = bytes.len() - FENCE * 4;
    bytes[..64].fill(CANARY);
    bytes[tail..].fill(CANARY);
    bytes[64..160].copy_from_slice(&r.data);
    bytes[160..164].copy_from_slice(&DONE.to_le_bytes());
    bytes[164] = 128;
    let progress = Progress {
        free: 4 << 30,
        created: 63,
        closed: 63,
        submitted: true,
        confirmed: true,
        gpu_ns: 536,
        wall_us: 3,
        ..Progress::default()
    };
    let proof = Receipt {
        context_free: 5 << 30,
        module_free: 5 << 30,
        progress,
        bytes,
    };
    Receipt::send(Ok(proof), &mut wire).unwrap();
    wire
}

#[test]
fn given_confirmed_bytes_when_read_twice_then_views_have_no_side_effects() {
    let packet = request();
    let out = packet.receive(wire(&packet).as_slice(), image()).unwrap();
    assert_eq!(out.count(), 1);
    assert_eq!(
        out.timing,
        Timing {
            gpu_ns: 536,
            wall_us: 3,
            launches: 1,
            total_gpu_ns: 536,
            total_wall_us: 3,
            buffer_bytes: 262144,
            free_before: 4 << 30
        }
    );
    assert!(out.record(usize::MAX).is_none());
    let row = out.record(0).unwrap();
    assert_eq!(row.get(16), Some(7));
    assert_eq!(row.word(41), 128);
    assert_eq!(row.get(usize::MAX), None);
    assert_eq!(row.get(65536), None);
}
#[test]
fn given_a_partial_or_changed_reply_when_receiving_then_fail_closed() {
    let p = request();
    let i = image();
    let mut data = wire(&p);
    assert_eq!(p.receive(&data[..80], i).unwrap_err(), Error::Reply);
    assert_eq!(p.receive(&data[..276], i).unwrap_err(), Error::Reply);
    data.push(3);
    assert_eq!(p.receive(data.as_slice(), i).unwrap_err(), Error::Reply);
    data.pop();
    data[276 + 64] ^= 1;
    assert_eq!(p.receive(data.as_slice(), i).unwrap_err(), Error::Reply);
    data[72] = 2;
    assert_eq!(p.receive(data.as_slice(), i).unwrap_err(), Error::Reply);
    data[0] ^= 1;
    assert_eq!(p.receive(data.as_slice(), i).unwrap_err(), Error::Image);
}
#[test]
fn given_a_closed_worker_when_submitting_then_the_child_is_reaped() {
    let mut raw = vec![];
    let p = request();
    p.send(&mut raw).unwrap();
    assert_eq!(raw.len(), 116);
    assert_eq!(
        p.submit(&mut Command::new("/usr/bin/false"), image())
            .unwrap_err(),
        Error::Worker
    );
    assert_eq!(
        p.submit(&mut Command::new("/bin/cat"), image())
            .unwrap_err(),
        Error::Image
    );
}

fn fixture(mode: Mode, fields: &[(usize, u32)]) -> Output {
    let mut bytes = vec![0; mode.stride() * 4];
    for &(i, value) in fields {
        bytes[4 * i..4 * i + 4].copy_from_slice(&value.to_le_bytes());
    }
    Output::new(
        mode,
        Receipt {
            bytes,
            context_free: 0,
            module_free: 0,
            progress: Progress::default(),
        },
    )
}
fn year() -> Output {
    fixture(
        Mode::Village,
        &[
            (16, 100),
            (20, 1),
            (43, 1),
            (44, 1),
            (45, 98),
            (46, 25),
            (51, 42),
            (53, 5),
            (54, 5),
            (56, 98),
            (128, 2),
            (131, u32::MAX),
            (132, u32::MAX),
            (133, 0),
            (134, 9),
            (141, 4),
            (142, 5),
            (149, 1),
            (4992, 4),
            (4993, 55),
            (4997, 3),
            (7400, 900),
            (7402, 1),
            (12001, 3),
            (12002, 1),
            (12007, 1),
            (12012, 1),
            (12016, 6),
            (12036, 1 | (2 << 9) | (2 << 18) | (1 << 20) | (2 << 21)),
            (12096, 81),
            (12097, 1 | (2 << 9) | (3 << 18) | (2 << 27)),
            (12098, 5),
            (12114, 7),
            (12121, 193),
            (12122, 18),
        ],
    )
}
#[test]
fn given_a_village_record_when_observed_then_totals_match_the_plan() {
    let result = year();
    let v = result.village(0).unwrap();
    assert_eq!(v.population(), 100);
    assert_eq!(v.living(), 98);
    assert_eq!(v.days(), 1);
    assert_eq!(v.households(), 25);
    assert_eq!(v.next(), 42);
    assert_eq!(v.credit(), [5, 5]);
    assert_eq!(v.totals()[0], 98);
    assert_eq!(v.plan().words()[0], 100);
    assert!(result.outcome(0).is_none());
}
#[test]
fn given_a_village_record_when_querying_people_then_parents_and_work_are_available() {
    let result = year();
    let v = result.village(0).unwrap();
    let person = v.resident(0).unwrap();
    assert_eq!(person.parents, [Some(4), Some(5)]);
    assert_eq!(person.workplace, None);
    assert_eq!(person.experience[0], 9);
    assert_eq!(v.resident(1).unwrap().parents, [None, None]);
    assert!(v.resident(100).is_none());
}
#[test]
fn given_a_village_record_when_querying_books_then_owner_bounds_are_checked() {
    let result = year();
    let v = result.village(0).unwrap();
    assert!(v.business(100).is_none());
    assert!(v.business(1).is_none());
    assert_eq!(v.business(0).unwrap().cash, 900);
    assert_eq!(v.household(0).unwrap().balance, [55, 0, 0]);
    assert!(v.household(25).is_none());
}
#[test]
fn given_a_packed_day_when_decoding_then_turns_shocks_and_rotation_are_independent() {
    let result = year();
    let village = result.village(0).unwrap();
    let day = village.day(0).unwrap();
    assert_eq!(day.turn(0), Some(2));
    assert_eq!(day.turn(1), Some(1));
    assert_eq!(day.turn(3), None);
    assert_eq!(day.counts()[7], 1);
    assert_eq!(day.shock(0), Some(18));
    assert_eq!(day.shock(1), None);
    assert_eq!(day.phases()[0], 7);
    assert_eq!(day.rotation(), [193, 0, 0]);
    assert!(village.day(1).is_none());
}
#[test]
fn given_a_packed_day_when_lookup_finds_a_contact_then_direction_is_preserved() {
    let result = year();
    let village = result.village(0).unwrap();
    let day = village.day(0).unwrap();
    let contact = day.choice(0).unwrap();
    assert_eq!(contact.met, Some(2));
    assert!(contact.initiated);
    assert_eq!(day.choice(1), None);
}
#[test]
fn given_a_packed_day_when_reading_purchases_then_meal_fields_are_independent() {
    let result = year();
    let village = result.village(0).unwrap();
    let day = village.day(0).unwrap();
    let meal = day.purchase(0).unwrap();
    assert_eq!(
        [
            meal.event,
            meal.household,
            meal.vendor,
            meal.buyer,
            meal.cost,
            meal.score
        ],
        [81, 1, 2, 3, 2, 5]
    );
    assert!(day.purchase(u32::MAX).is_none());
}
#[test]
fn given_an_inconsistent_record_when_decoding_then_unsafe_offsets_are_unreachable() {
    assert!(fixture(Mode::History, &[]).village(0).is_none());
    assert!(fixture(Mode::Village, &[(42, 1)]).village(0).is_none());
    assert!(fixture(Mode::Village, &[]).village(0).is_none());
    assert!(
        fixture(Mode::Village, &[(43, 1), (44, 366)])
            .village(0)
            .is_none()
    );
    assert!(
        fixture(Mode::Village, &[(43, 1), (16, 301)])
            .village(0)
            .is_none()
    );
    assert!(
        fixture(Mode::Village, &[(43, 1), (46, 301)])
            .village(0)
            .is_none()
    );
    assert!(
        fixture(Mode::Advance, &[(65536 + 43, 1)])
            .village(0)
            .is_some()
    );
}

#[test]
fn given_a_replayed_plan_when_creating_the_next_payload_then_the_horizon_only_moves_forward() {
    let g = Gpu {
        worker: "/no-such-worker".into(),
        root: ".".into(),
        image: image(),
        selection: Selection::Reference,
        cache: None,
    };
    let batch = year();
    let v = batch.village(0).unwrap();
    let mut data = vec![];
    v.save(&mut data).unwrap();
    assert_eq!(g.reopen(data.as_slice(), 128).unwrap_err(), Error::Worker);
    data.push(2);
    assert_eq!(g.reopen(data.as_slice(), 128).unwrap_err(), Error::Archive);
    assert_eq!(g.advance(&[(v, 0)], 128).unwrap_err(), Error::Shape);
    assert_eq!(g.advance(&[(v, 366)], 128).unwrap_err(), Error::Shape);
    assert_eq!(g.advance(&[(v, 2); 33], 128).unwrap_err(), Error::Shape);
    assert_eq!(g.advance(&[(v, 3)], 64).unwrap_err(), Error::Worker);
    assert_eq!(g.run(Mode::Advance, &[[0]], 128).unwrap_err(), Error::Shape);
}
#[test]
fn given_a_rule_row_when_reading_then_never_publish_data_on_refusal() {
    use hermeneutic_schema::rule::{RESULT, Refusal, Rule};
    let row = |op: Rule, reason: u32, n: u32| {
        fixture(
            Mode::History,
            &[
                (16, op as u32),
                (RESULT, reason),
                (RESULT + 1, n),
                (RESULT + 2, 12),
            ],
        )
    };
    let x = row(Rule::Calendar, 0, 1);
    let out = x.outcome(0).unwrap();
    assert_eq!(out.rule, Rule::Calendar);
    assert_eq!(out.values().collect::<Vec<_>>(), [12]);
    assert_eq!(
        row(Rule::Counter, 1, 0).outcome(0).unwrap().refusal,
        Some(Refusal::Invalid)
    );
    assert!(row(Rule::Counter, 1, 1).outcome(0).is_none());
    assert!(row(Rule::Counter, 0, 221).outcome(0).is_none());
    assert!(row(Rule::Counter, 99, 0).outcome(0).is_none());
    assert!(row(Rule::Project, 0, 1).outcome(0).is_none());
}

#[test]
fn given_a_budget_when_reading_then_never_expose_scratch_as_result_fields() {
    use hermeneutic_schema::rule::{RESULT, Rule};
    let row = fixture(
        Mode::Budget,
        &[
            (16, Rule::Basket as u32),
            (RESULT + 1, 1),
            (RESULT + 2, 12),
            (512, 7),
        ],
    );
    assert_eq!(row.outcome(0).unwrap().values().collect::<Vec<_>>(), [12]);
    assert_eq!(Mode::Budget.limit(), 128);
    assert!(Mode::Budget.cooperative());
    assert!(row.village(0).is_none());
}

#[test]
fn given_excess_data_when_creating_a_call_then_each_mode_checks_its_capacity() {
    use crate::{Call, Rule};
    assert_eq!(Call::new(Rule::Basket, &[0; 255]), Err(Error::Shape));
    assert_eq!(Call::new(Rule::Research, &[0; 1023]), Err(Error::Shape));
}
#[test]
fn given_mixed_sizes_when_packing_then_bound_and_zero_pad_each_command() {
    use crate::{Call, Rule};
    let big = Call::new(Rule::Milling, &[7; 1022]).unwrap();
    let small = Call::new(Rule::Research, &[4, 1]).unwrap();
    let pair = [big, small];
    let request = Request::calls(Mode::Milling, &pair, 128).unwrap();
    assert_eq!(request.data.len(), 8192);
    assert_eq!(&request.data[4092..4096], &7_u32.to_le_bytes());
    assert_eq!(&request.data[4096..4100], &99_u32.to_le_bytes());
    assert_eq!(&request.data[4100..4104], &2_u32.to_le_bytes());
    assert_eq!(&request.data[4108..4112], &1_u32.to_le_bytes());
    assert!(request.data[4112..].iter().all(|&b| b == 0));
}
#[test]
fn given_mixed_sizes_when_packing_then_an_invalid_block_or_module_is_refused() {
    use crate::{Call, Rule};
    let big = Call::new(Rule::Milling, &[7; 1022]).unwrap();
    let small = Call::new(Rule::Research, &[4, 1]).unwrap();
    let pair = [big, small];
    assert!(Request::calls(Mode::Milling, &pair, 15).is_err());
    assert!(Request::calls(Mode::Market, &pair, 128).is_err());
}

#[test]
fn given_a_wide_response_when_reading_then_preserve_the_immediate_boundary() {
    use crate::Rule;
    let packet = |n| {
        fixture(
            Mode::Milling,
            &[(16, Rule::Research as u32), (1043, n), (2031, 71)],
        )
    };
    assert_eq!(packet(988).outcome(0).unwrap().values().last(), Some(71));
    assert!(packet(989).outcome(0).is_none());
}

#[test]
fn given_a_new_supervisor_when_a_cache_is_requested_then_the_path_is_private_to_the_client() {
    let mut gpu = Gpu {
        worker: "not-used".into(),
        root: ".".into(),
        image: image(),
        selection: Selection::Reference,
        cache: None,
    };
    let cold = gpu.command().unwrap();
    assert_eq!(cold.get_args().count(), 2);
    let root = std::env::var_os("HC_TEST_CACHE_PARENT").unwrap_or_else(|| ".".into());
    gpu = gpu.with_jit_cache(root).unwrap();
    let hot = gpu.command().unwrap();
    assert_eq!(hot.get_args().count(), 4);
    assert_eq!(
        hot.get_args().nth(2),
        Some(std::ffi::OsStr::new("--session-cache"))
    );
    assert!(
        hot.get_args()
            .last()
            .unwrap()
            .to_str()
            .unwrap()
            .parse::<u32>()
            .is_ok()
    );
}
#[test]
fn given_an_impossible_cache_when_requested_then_the_client_reports_the_error_explicitly() {
    let gpu = Gpu {
        worker: ".".into(),
        root: ".".into(),
        image: image(),
        selection: Selection::Reference,
        cache: None,
    };
    assert_eq!(gpu.with_jit_cache("Cargo.toml").unwrap_err(), Error::Cache);
}

#[cfg(unix)]
mod recordings;
#[cfg(unix)]
mod tape;
mod village;

#[test]
fn given_a_local_cuda_client_when_submitting_then_only_the_simulation_policy_changes() {
    let root = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../kernels/probe/reviewed"
    ));
    let local = Gpu::open_local_cuda("hc-guard", root).unwrap();
    let reference = Gpu::open("hc-guard", root).unwrap();
    let cmd = local.command().unwrap();
    assert_eq!(
        cmd.get_args().collect::<Vec<_>>(),
        [std::ffi::OsStr::new("simulate-local"), root.as_os_str()]
    );
    assert_eq!(
        cmd.get_program(),
        reference.command().unwrap().get_program()
    );
    assert_eq!(local.image, reference.image);
    assert_eq!(
        reference.command().unwrap().get_args().next().unwrap(),
        "simulate"
    );
}

#[test]
fn given_a_missing_module_when_opening_local_cuda_then_no_executable_is_loaded() {
    assert_eq!(
        Gpu::open_local_cuda("missing", "/dev/null").unwrap_err(),
        Error::Image
    );
}

#[test]
fn given_local_cuda_with_cache_when_submitting_then_the_profile_is_preserved() {
    let root = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../kernels/probe/reviewed"
    ));
    let cache = std::env::var_os("HC_TEST_CACHE_PARENT").unwrap_or_else(|| ".".into());
    let gpu = Gpu::open_local_cuda("hc-guard", root)
        .unwrap()
        .with_jit_cache(cache)
        .unwrap();
    let cmd = gpu.command().unwrap();
    assert_eq!(cmd.get_args().next().unwrap(), "simulate-local");
    assert_eq!(cmd.get_args().nth(2).unwrap(), "--session-cache");
}
