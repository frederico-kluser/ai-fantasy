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

use fixtures::rejected;

#[test]
fn given_an_unregistered_profile_when_reading_or_writing_then_refuse_it() {
    assert_eq!(wire::envelope(0, &[b"x"]), Err(Error::Format));
    assert_eq!(wire::decode(0, &sample()), Err(Error::Rules));
}

#[test]
fn given_a_resealed_header_without_the_last_rules_byte_when_opening_then_refuse() {
    let mut bytes = sample();
    bytes.truncate(23 + 8);
    resign(&mut bytes);
    assert_eq!(wire::decode(RULES, &bytes), Err(Error::Format));
}

#[test]
fn given_an_empty_record_table_or_frame_when_framing_then_reject_both() {
    assert_eq!(wire::records(&[] as &[&[u8]]), Err(Error::Format));
    assert_eq!(wire::split(&[]), Err(Error::Format));
    assert_eq!(wire::split(&[1, 0, 0, 0, 0, 0, 0, 0]), Err(Error::Format));
    assert_eq!(wire::split(&[1, 0, 0, 0, 1]), Err(Error::Format));
}

#[test]
fn given_a_full_record_table_when_appending_a_numbered_frame_then_refuse_the_extra() {
    let mut table = wire::records(&[b"x"; 4096]).unwrap();
    assert_eq!(wire::split(&table).unwrap().len(), 4096);
    table.extend(4097u32.to_le_bytes());
    table.extend([1, 0, 0, 0, 3]);
    assert_eq!(wire::split(&table), Err(Error::Format));
    assert_eq!(wire::split(&vec![0; LIMIT + 1]), Err(Error::Format));
}

#[test]
fn given_alternative_game_reports_when_archiving_then_preserve_identity_and_kind() {
    let answer = |outcome| Step::Answer(WalkReply { key: KEY, outcome });
    let arrived = answer(WalkOutcome::Arrived { at: ARRIVAL });
    let blocked = answer(WalkOutcome::Blocked { at: ARRIVAL });
    assert_eq!(wire::steps(&wire::commands(&[arrived])), Ok(vec![arrived]));
    assert_eq!(wire::steps(&wire::commands(&[blocked])), Ok(vec![blocked]));
}

#[test]
fn given_a_fork_with_an_oversized_id_or_unused_fields_when_decoding_then_refuse() {
    let mut bytes = wire::commands(&[Step::Fork(3)]);
    bytes[13] = 1;
    assert_eq!(wire::steps(&bytes), Err(Error::Format));
    bytes[13] = 0;
    bytes[17] = 1;
    assert_eq!(wire::steps(&bytes), Err(Error::Format));
    let mut close = wire::commands(&[Step::Finish]);
    close[9] = 3;
    assert_eq!(wire::steps(&close), Err(Error::Format));
}

#[test]
fn given_a_full_journal_when_forking_then_reserve_two_commands_without_mutation() {
    let gpu = unavailable();
    let mut world = recorded(&gpu);
    world.steps = (3..16).map(Step::Fork).collect();
    assert_eq!(wire::capacity(&world.steps), Ok(()));
    world.steps.push(Step::Fork(16));
    let before = world.save().unwrap();
    assert_eq!(world.fork(17).err(), Some(Error::Format));
    assert!(before == world.save().unwrap());
}

#[test]
fn given_an_invalid_command_count_when_reading_then_reject_the_whole_journal() {
    assert_eq!(wire::steps(&[]), Err(Error::Format));
    assert_eq!(
        wire::steps(&wire::commands(&[Step::Finish; 17])),
        Err(Error::Format)
    );
}

#[test]
fn given_a_reset_after_the_header_when_reading_then_report_the_transport_failure() {
    let gpu = unavailable();
    let bytes = recorded(&gpu).save().unwrap();
    let reader = bytes[..24].chain(fixtures::InterruptedStream);
    let error = Archive::read(&gpu, RULES, reader, 17).err();
    assert_eq!(error, Some(Error::Io(io::ErrorKind::ConnectionReset)));
}

#[test]
fn given_wrong_price_or_walk_magic_when_reopening_then_refuse_before_replay() {
    assert_eq!(rejected(&[(2, b"HCE2LE\r\n")]), Error::Format);
    assert_eq!(rejected(&[(6, b"HCD2")]), Error::Format);
}

#[test]
fn given_an_oversized_market_when_resealed_then_preserve_room_for_the_month() {
    assert_eq!(rejected(&[(1, &vec![1; MARKET_LIMIT + 1])]), Error::Format);
}

#[test]
fn given_a_missing_or_short_grant_pair_when_reopening_then_refuse_before_replay() {
    let receipts = wire::records(&[b"1", b"2", b"3"]).unwrap();
    let absent = wire::records(&[&receipts]).unwrap();
    let short = wire::records(&[receipts.as_slice(), &[0; 95]]).unwrap();
    assert_eq!(rejected(&[(1, &absent)]), Error::Format);
    assert_eq!(rejected(&[(1, &short)]), Error::Format);
}

#[test]
fn given_two_market_records_with_both_grants_when_reopening_then_refuse() {
    let receipts = wire::records(&[b"1", b"2"]).unwrap();
    let short = wire::records(&[receipts.as_slice(), &[0; 96]]).unwrap();
    assert_eq!(rejected(&[(1, &short)]), Error::Format);
}

#[test]
fn given_a_foreign_seller_history_when_reopening_then_check_both_cuts() {
    let lives = wire::records(&[b"HCL1LE\r\n", b"HCL2LE\r\n"]).unwrap();
    assert_eq!(rejected(&[(3, &lives)]), Error::Format);
    assert_eq!(rejected(&[(5, &lives)]), Error::Format);
}

#[test]
fn given_a_close_command_when_reopening_then_require_the_month_only_after_close() {
    let close = wire::commands(&[Step::Finish]);
    assert_eq!(rejected(&[(4, &close)]), Error::Format);
    assert_eq!(rejected(&[(9, b"HCX2")]), Error::Format);
    assert!(matches!(
        rejected(&[(4, &close), (9, b"HCX2")]),
        Error::Device(_)
    ));
}

#[cfg(unix)]
#[test]
fn given_a_saved_world_when_publishing_a_second_cut_then_keep_the_first_verbatim() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let path = std::env::temp_dir().join(format!("hc-visit-{}-cut", std::process::id()));
    let gpu = unavailable();
    let mut world = recorded(&gpu);
    let first = world.save().unwrap();
    world.publish(&path).unwrap();
    world.steps.push(Step::Fork(3));
    assert_eq!(
        world.publish(&path),
        Err(Error::Io(io::ErrorKind::AlreadyExists))
    );
    assert!(fs::read(&path).unwrap() == first);
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
    fs::remove_file(path).unwrap();
}

#[test]
fn given_a_purchase_without_a_profile_when_joining_then_refuse() {
    let visit = Visit::recorded();
    assert_eq!(
        visit.purchase().confirm(0, &visit.census),
        Err(Error::Format)
    );
}

#[test]
fn given_a_pass_or_engine_control_when_joining_then_refuse_the_delegated_profile() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.origin.pass = Some(crate::goals::Reservation {
        id: 1,
        actor: 7,
        offer: 15010,
        until: ARRIVAL as u32,
    });
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Format));
    p.origin.pass = None;
    p.origin.control = Control::Engine;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Format));
}

#[test]
fn given_a_different_map_population_or_crisis_when_joining_then_refuse() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.origin.map = Visit::map(11, false);
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
    p.origin.map = Visit::map(10, true);
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_a_visit_without_retention_when_joining_then_refuse_even_the_same_market() {
    let mut visit = Visit::recorded();
    visit.census = Census::visit_without_retention();
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_later_census_when_joining_then_reject_a_payment_after_the_cut() {
    let visit = Visit::recorded();
    let next = Census::visit_day_sixteen();
    assert_eq!(visit.census.market(), next.market());
    assert_eq!(visit.purchase().confirm(RULES, &next), Err(Error::Mismatch));
}

#[test]
fn given_a_changed_quote_when_joining_then_require_the_census_market() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.market.quote += 1;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_a_clock_after_payment_when_joining_then_require_a_single_cut() {
    let mut visit = Visit::recorded();
    visit.clock.now += 1;
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_sale_for_another_lot_or_buyer_when_joining_then_refuse() {
    let mut visit = Visit::recorded();
    visit.prices = Prices::visit_with_other_lot();
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
    visit.prices = Prices::visit_with_other_buyer();
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_denied_payment_when_joining_then_reject_the_realized_price() {
    let mut visit = Visit::recorded();
    visit.ledger.visit_receipt_mut(15031).status = Status::Denied;
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_foreign_hold_when_joining_then_refuse_the_buyers_payment() {
    let mut visit = Visit::recorded();
    visit.ledger.visit_receipt_mut(15030).actor = 8;
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_paid_claim_without_pickup_when_joining_then_refuse() {
    let mut visit = Visit::recorded();
    let hold = visit.ledger.visit_receipt_mut(15030);
    hold.claim.as_mut().unwrap().pending = None;
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_refused_grant_when_joining_then_require_both_service_and_return() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.grants[0].granted = false;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
    p.grants[0].granted = true;
    p.grants[1].granted = false;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_a_foreign_homecoming_when_joining_then_refuse() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.grants[1].event.actor = 8;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_a_busy_clock_when_joining_then_refuse_to_repeat_an_event() {
    let mut visit = Visit::recorded();
    let event = visit.purchase().grants[1].event;
    visit.clock.events.push(event);
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_return_overlapping_service_when_joining_then_refuse() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.grants[0].event.due = p.grants[1].event.start + 1;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_a_displaced_return_when_joining_then_require_the_payment_second() {
    let visit = Visit::recorded();
    let mut p = visit.purchase();
    p.grants[1].event.due -= 1;
    assert_eq!(p.confirm(RULES, &visit.census), Err(Error::Mismatch));
}

#[test]
fn given_an_advanced_draw_cursor_when_joining_then_refuse_a_third_authorization() {
    let mut visit = Visit::recorded();
    visit.clock.cursor = 3;
    assert_eq!(
        visit.purchase().confirm(RULES, &visit.census),
        Err(Error::Mismatch)
    );
}

#[test]
fn given_a_changed_buyer_balance_when_joining_then_require_the_ledger_opening() {
    let visit = Visit::recorded();
    let changed = Census::visit_with_less_cash();
    assert_eq!(
        visit.purchase().confirm(RULES, &changed),
        Err(Error::Mismatch)
    );
}
