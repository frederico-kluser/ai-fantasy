use super::*;
use crate::journal::checksum;

const RULES: u64 = 91;
const KEY: ActionKey = ActionKey {
    branch: 3,
    revision: 15403,
    id: 15408,
};
const ARRIVAL: u64 = 1296408;
const REPORT: WalkReply = WalkReply {
    key: KEY,
    outcome: WalkOutcome::DoorLocked { at: ARRIVAL },
};

fn sample() -> Vec<u8> {
    let parts: Vec<_> = (0..wire::FIELDS).map(|i| vec![i as u8; 8]).collect();
    wire::pack(RULES, &parts).unwrap()
}

fn resign(bytes: &mut [u8]) {
    let end = bytes.len() - 8;
    let sum = checksum(&bytes[..end]);
    bytes[end..].copy_from_slice(&sum.to_le_bytes());
}

#[test]
fn given_a_numbered_archive_when_opening_then_preserve_every_byte_in_order() {
    let pack = sample();
    let parts = wire::decode(RULES, &pack).unwrap();
    assert_eq!(parts.len(), wire::FIELDS);
    assert_eq!(parts[1], &[1; 8]);
    assert_eq!(wire::pack(RULES, &parts).unwrap(), pack);
}

#[test]
fn given_a_different_profile_when_opening_then_do_not_replace_the_good_pack() {
    let pack = sample();
    assert_eq!(wire::decode(92, &pack), Err(Error::Rules));
    assert!(wire::decode(RULES, &pack).is_ok());
}

#[test]
fn given_a_new_ruleset_when_opening_then_refuse_even_with_a_valid_checksum() {
    let mut pack = sample();
    pack[16] ^= 1;
    resign(&mut pack);
    assert_eq!(wire::decode(RULES, &pack), Err(Error::Rules));
}

#[test]
fn given_two_identical_section_numbers_when_opening_then_refuse() {
    let mut pack = sample();
    pack[24..28].copy_from_slice(&2u32.to_le_bytes());
    resign(&mut pack);
    assert_eq!(wire::decode(RULES, &pack), Err(Error::Format));
}

#[test]
fn given_a_damaged_record_when_opening_then_refuse() {
    let mut pack = sample();
    pack[35] ^= 1;
    assert_eq!(wire::decode(RULES, &pack), Err(Error::Format));
}

#[test]
fn given_incomplete_sections_when_reopening_then_refuse_even_if_resealed() {
    let mut bytes = sample();
    bytes.truncate(bytes.len() - 1);
    resign(&mut bytes);
    assert_eq!(wire::decode(RULES, &bytes), Err(Error::Format));
    assert_eq!(wire::decode(RULES, &[]), Err(Error::Format));
    assert_eq!(wire::pack(RULES, &[vec![5]]), Err(Error::Format));
}

#[test]
fn given_a_trailing_byte_when_reopening_then_refuse_even_if_resealed() {
    let mut bytes = sample();
    bytes.push(0);
    resign(&mut bytes);
    assert_eq!(wire::decode(RULES, &bytes), Err(Error::Format));
}

#[test]
fn given_an_oversized_private_frame_when_writing_then_refuse_before_growth() {
    let mut bytes = vec![3; 12];
    assert_eq!(
        wire::append(&mut bytes, &vec![5; LIMIT]),
        Err(Error::Format)
    );
    assert_eq!(bytes, &[3; 12]);
    assert_eq!(wire::decode(RULES, &vec![5; LIMIT + 1]), Err(Error::Format));
}

#[test]
fn given_a_branch_and_door_when_restoring_commands_then_retain_the_issuing_key() {
    let commands = [Step::Fork(3), Step::Answer(REPORT), Step::Finish];
    let bytes = wire::commands(&commands);
    assert_eq!(wire::steps(&bytes).unwrap(), commands);
    assert_eq!(wire::steps(&bytes[..bytes.len() - 1]), Err(Error::Format));
}

#[test]
fn given_a_mixed_observation_when_restoring_then_require_exact_action_identity() {
    let key = ActionKey { branch: 4, ..KEY };
    let report = WalkReply { key, ..REPORT };
    let bytes = wire::commands(&[Step::Answer(REPORT)]);
    assert_ne!(wire::steps(&bytes).unwrap(), [Step::Answer(report)]);
    assert_eq!(wire::steps(&[0; 41]), Err(Error::Format));
}

#[test]
fn given_a_future_command_when_restoring_then_reject_unknown_tags_or_fields() {
    let mut bytes = wire::commands(&[Step::Finish]);
    bytes[1] = 88;
    assert_eq!(wire::steps(&bytes), Err(Error::Format));
    bytes[1] = 3;
    bytes[10] = 1;
    assert_eq!(wire::steps(&bytes), Err(Error::Format));
}

#[test]
fn given_market_records_when_appending_then_require_nonempty_bounded_receipts() {
    assert_eq!(wire::records(&[b"".as_slice()]), Err(Error::Format));
    assert_eq!(
        wire::records(&[b"abc".as_slice(); 4097]),
        Err(Error::Format)
    );
    let bytes = wire::records(&[b"one", b"two"]).unwrap();
    assert_eq!(wire::split(&bytes).unwrap(), [b"one", b"two"]);
    assert!(wire::split(&bytes[1..]).is_err());
}

#[cfg(unix)]
#[test]
fn given_a_valid_generation_when_publishing_again_then_preserve_private_original() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let path = std::env::temp_dir().join(format!("hc-world-{}-cut", std::process::id()));
    let pack = sample();
    wire::publish(&path, &pack).unwrap();
    assert!(wire::publish(&path, b"different").is_err());
    assert_eq!(fs::read(&path).unwrap(), pack);
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
    fs::remove_file(path).unwrap();
}

mod fixtures;
use fixtures::{Visit, recorded, unavailable};

#[test]
fn given_a_different_root_branch_when_joining_the_retained_market_then_refuse() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.origin.key.branch = 1;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_a_foreign_clock_when_linking_the_service_then_refuse() {
    let mut visit = Visit::recorded();
    visit.clock.seed = 92;
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_repeated_authorization_when_joining_the_clock_then_refuse() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.grants[1].event.id = p.grants[0].event.id;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_a_fourth_market_record_when_framing_then_retain_it_verbatim() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    let prefix = p.confirm(RULES, &visit.census).unwrap();
    p.records.push(vec![7, 5, 3]);
    let whole = p.confirm(RULES, &visit.census).unwrap();
    let sale = wire::split(&whole).unwrap();
    assert_eq!(wire::split(sale[0]).unwrap().last().unwrap(), &[7, 5, 3]);
    assert_eq!(sale[1], wire::split(&prefix).unwrap()[1]);
}

#[test]
fn given_a_missing_market_record_when_starting_then_reject_before_dispatch() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.records.pop();
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Format));
}

#[test]
fn given_a_changed_sale_when_binding_the_reserved_lot_then_refuse() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.origin.order = 15029;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_an_invalid_device_width_when_building_then_no_world_is_exposed() {
    let visit = Visit::recorded();
    let gpu = unavailable();
    let result = World::start(&gpu, RULES, visit.census.clone(), visit.purchase(), 17);
    assert!(matches!(result, Err(Error::History(_))));
}

#[test]
fn given_a_transport_refusal_when_forking_then_leave_the_original_bytes_untouched() {
    let gpu = unavailable();
    let world = recorded(&gpu);
    let before = world.save().unwrap();
    assert_eq!(world.fork(2).err(), Some(Error::Mismatch));
    assert!(world.fork(3).is_err());
    assert!(world.save().unwrap() == before);
}

#[test]
fn given_a_broken_transport_when_answering_then_preserve_the_departure_and_clock() {
    let gpu = unavailable();
    let mut world = recorded(&gpu);
    let first = world.since(None).unwrap().unwrap();
    let before = world.save().unwrap();
    let key = world.pending().unwrap().key();
    assert!(world.answer(WalkReply { key, ..REPORT }).is_err());
    assert!(world.since(Some(first.cursor)).unwrap().is_none());
    assert!(world.finish(Order::Forward).is_err());
    assert!(world.month().is_none());
    assert!(world.save().unwrap() == before);
}

#[test]
fn given_a_partial_export_when_reopening_then_refuse_and_keep_the_last_generation() {
    let gpu = unavailable();
    let world = recorded(&gpu);
    let file = world.save().unwrap();
    assert_eq!(
        Archive::read(&gpu, RULES, &file[..30], 17).err(),
        Some(Error::Format)
    );
    assert_eq!(
        Archive::read(&gpu, 92, file.as_slice(), 17).err(),
        Some(Error::Rules)
    );
    assert!(Archive::read(&gpu, RULES, file.as_slice(), 17).is_err());
    assert!(world.save().unwrap() == file);
}

#[test]
fn given_two_readers_when_exporting_then_keep_both_private_archives_and_the_open_walk() {
    let gpu = unavailable();
    let world = recorded(&gpu);
    let file = world.save().unwrap();
    let frames = wire::decode(RULES, &file).unwrap();
    let [buyer, seller] = world.histories();
    let lives = wire::split(frames[5]).unwrap();
    assert!(lives[0] == buyer.save().unwrap() && lives[1] == seller.save().unwrap());
    assert!(lives[0] != lives[1]);
    assert!(frames[6] == world.walk().save());
    assert!(frames[7] == world.walk().confirmed());
    assert!(frames[0] == world.census().save());
}

#[test]
fn given_the_local_compatibility_code_when_framing_then_include_all_device_program_ids() {
    let source = concat!(
        include_str!("../../../../kernels/metal/build.py"),
        "\0",
        include_str!("../../../../kernels/metal/society_bridge.py"),
        "\0",
        include_str!("../../../../kernels/metal/history_bridge.py"),
        "\0",
        include_str!("../../../../kernels/metal/bridge.py")
    );
    assert!(sample()[16..24] == checksum(source.as_bytes()).to_le_bytes());
}

#[test]
fn given_another_internal_profile_when_exporting_then_keep_its_own_section_count() {
    let bytes = wire::envelope(92, &[b"one", b"two"]).unwrap();
    assert_eq!(wire::sections(92, &bytes).unwrap(), [b"one", b"two"]);
    assert_eq!(wire::decode(RULES, &bytes), Err(Error::Rules));
    assert_eq!(wire::decode(92, &bytes), Err(Error::Format));
}

#[test]
fn given_a_resealed_missing_life_when_reopening_then_refuse_before_device_submission() {
    let gpu = unavailable();
    let file = recorded(&gpu).save().unwrap();
    let mut parts = wire::decode(RULES, &file).unwrap();
    let one = wire::records(&[wire::split(parts[5]).unwrap()[0]]).unwrap();
    parts[5] = &one;
    let changed = wire::pack(RULES, &parts).unwrap();
    assert_eq!(
        Archive::read(&gpu, RULES, changed.as_slice(), 17).err(),
        Some(Error::Format)
    );
}

#[test]
fn given_market_data_too_large_to_keep_a_month_when_joining_then_refuse_the_root() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.records.push(vec![0; LIMIT - 4 * 1024 * 1024]);
    assert_eq!(p.confirm(RULES, &visit.census).err(), Some(Error::Format));
}
