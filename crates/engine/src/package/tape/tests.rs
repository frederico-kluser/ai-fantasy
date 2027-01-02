use super::*;

fn plain() -> Tape {
    Tape::new(b"world".to_vec(), vec![9, 8, 7, 6]).unwrap()
}

#[test]
fn given_a_physical_reply_when_reopening_then_bind_all_fields_and_order() {
    let mut t = plain();
    t.add("WAIT", "WALK", vec![1, 2]).unwrap();
    t.fork(5).unwrap();
    t.add("REPORT 5 2 1 blocked 14400", "EVENT", vec![3])
        .unwrap();
    let blob = t.save().unwrap();
    let mut steps = read(b"world", &blob).unwrap().into_iter();
    assert_eq!(steps.next(), Some(Step::Game("WAIT")));
    assert_eq!(steps.next(), Some(Step::Fork(5)));
    assert_eq!(steps.next(), Some(Step::Game("REPORT 5 2 1 blocked 14400")));
    assert!(steps.next().is_none());
    t.verify(&blob).unwrap();
}

#[test]
fn given_an_installed_village_when_a_different_origin_is_named_then_reject() {
    let bytes = plain().save().unwrap();
    assert_eq!(read(b"another", &bytes), Err(Error::Mismatch));
    assert_eq!(read(b"world", &bytes).unwrap(), Vec::<Step>::new());
}

#[test]
fn given_missing_device_words_when_adding_a_turn_then_retain_the_last_checkpoint() {
    let mut t = plain();
    let blob = t.save().unwrap();
    assert!(t.add("DAY", "DAY 1", vec![]).is_err());
    assert!(t.add("DAY", "", vec![2]).is_err());
    assert!(t.add("@7", "fork", vec![2]).is_err());
    assert!(t.fork(0).is_err());
    assert!(t.verify(&blob).is_ok());
}

#[test]
fn given_an_altered_private_output_when_verifying_then_a_valid_checksum_is_insufficient() {
    let mut first = plain();
    let mut copy = plain();
    first.add("DAY", "DAY 1", vec![1]).unwrap();
    copy.add("DAY", "DAY 1", vec![2]).unwrap();
    assert_eq!(first.verify(&copy.save().unwrap()), Err(Error::Mismatch));
}

#[test]
fn given_a_malformed_command_when_reading_a_resealed_history_then_never_execute_it() {
    assert!(step(b"@0").is_err());
    assert!(step(b"@01").is_err());
    assert!(step(b"@").is_err());
    assert!(step(b"DAY\n").is_err());
    assert!(step(&[255]).is_err());
    assert!(step(&[b'X'; 257]).is_err());
    assert!(step(b"").is_err());
}

#[test]
fn given_an_oversized_command_list_when_recording_then_stop_at_the_previous_revision() {
    let mut t = plain();
    for n in 1..=COUNT {
        t.fork(n as u64).unwrap();
    }
    let blob = t.save().unwrap();
    assert_eq!(read(b"world", &blob).unwrap().len(), COUNT);
    assert!(t.fork(999).is_err());
    t.verify(&blob).unwrap();
}

#[test]
fn given_incomplete_records_when_reading_then_reject_stray_or_truncated_sections() {
    let blob = wire::envelope(SAVE, &[b"world".as_slice(), b"bad"]).unwrap();
    assert!(read(b"world", &blob).is_err());
    let blob = wire::envelope(SAVE, &[b"world".as_slice()]).unwrap();
    assert!(read(b"world", &blob).is_err());
    assert!(Tape::new(vec![0], vec![]).is_err());
}

#[test]
fn given_too_many_focus_changes_when_approaching_the_limit_then_keep_room_for_all_physical_replies()
{
    let mut t = plain();
    for n in 1..=196 {
        t.fork(n).unwrap();
    }
    assert!(t.room(0, false).is_err());
    assert!(t.room(0, true).is_ok());
    assert!(t.room(30, false).is_ok());
}

fn capture(words: &[u32]) -> Vec<u8> {
    words.iter().copied().flat_map(u32::to_le_bytes).collect()
}

fn sample() -> Tape {
    Tape::new(b"colony".to_vec(), capture(&[14, 20, 1, 1, 4, 7])).unwrap()
}

#[test]
fn given_two_job_families_when_inspecting_a_branch_then_keep_every_device_word() {
    let mut tape = sample();
    tape.add(
        "WAIT",
        "WALK",
        capture(&[4, 14, 1, 2, 5, 6, 7, 14, 1, 0, 1, 8]),
    )
    .unwrap();
    tape.fork(2).unwrap();
    let cut = tape.save().unwrap();
    let trace = transactions(b"colony", &cut).unwrap();
    assert_eq!(trace.len(), 3);
    assert_eq!(
        (trace[0].job, trace[0].operation, trace[0].command),
        (14, 20, "")
    );
    assert_eq!(
        (trace[1].job, trace[1].operation, trace[1].response),
        (4, 14, "WALK")
    );
    assert_eq!(trace[1].input, capture(&[5]));
    assert_eq!(trace[1].output, capture(&[6, 7]));
    assert_eq!(trace[2].command, "WAIT");
    assert_eq!(trace[2].operation, 1);
    assert_eq!(trace[2].output, capture(&[8]));
    assert_eq!(transactions(b"other", &cut), Err(Error::Mismatch));
}

#[test]
fn given_a_truncated_ledger_when_inspecting_then_reject_even_a_resealed_cut() {
    let mut t = sample();
    t.add("DAY", "DAY 1", capture(&[4, 14, 0, 1])).unwrap();
    assert_eq!(
        transactions(b"colony", &t.save().unwrap()),
        Err(Error::Format)
    );
}

#[test]
fn given_a_malformed_device_header_when_decoding_then_never_overrun_the_ledger() {
    let mut t = sample();
    t.add("DAY", "DAY 1", capture(&[14, 23, u32::MAX, 0]))
        .unwrap();
    assert_eq!(
        transactions(b"colony", &t.save().unwrap()),
        Err(Error::Format)
    );
    assert_eq!(
        transactions(b"world", &plain().save().unwrap()),
        Err(Error::Format)
    );
}

#[test]
fn given_a_different_fork_identity_when_auditing_then_do_not_skip_the_fork() {
    let mut t = sample();
    t.push(wire::records(&[b"@2".as_slice(), b"fork", &3u64.to_le_bytes()]).unwrap())
        .unwrap();
    assert_eq!(
        transactions(b"colony", &t.save().unwrap()),
        Err(Error::Mismatch)
    );
}
