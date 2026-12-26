use super::*;

fn bytes() -> Vec<u8> {
    let mut data = Vec::new();
    recorded(2, &script()).save(&mut data).unwrap();
    data
}

#[test]
fn given_a_committed_session_when_saved_twice_then_deterministic_bytes_ignore_cuts() {
    let full = recorded(2, &script());
    let first = recorded(0, &script()[..5]);
    let run = Run::resume(&first, &script()[5..]).unwrap();
    let continued = run.confirmed(&vector(1).1[1..]).unwrap();
    let mut file = Vec::new();
    continued.save(&mut file).unwrap();
    assert!(full == continued);
    assert_eq!(file, bytes());
}

#[test]
fn given_a_log_when_the_envelope_is_opened_then_its_recipe_and_expected_bytes_are_preserved() {
    let log = recorded(2, &script());
    let file = bytes();
    let raw = archive::read(&file[..]).unwrap();
    assert!(raw.log == log.log);
    assert_eq!(&*raw.final_state, log.state().words());
    assert_eq!(raw.log.steps[5].command(), script()[5].encode());
}

#[test]
fn given_a_damaged_archive_when_parsed_then_no_worker_is_needed() {
    let mut file = bytes();
    let n = file.len();
    assert_eq!(archive::read(&file[..n - 1]).err(), Some(Failure::Format));
    file[45] ^= 16;
    assert_eq!(archive::read(&file[..]).err(), Some(Failure::Format));
    file[45] ^= 16;
    file.push(0);
    assert_eq!(archive::read(&file[..]).err(), Some(Failure::Format));
}

#[test]
fn given_an_obsolete_or_unbounded_header_when_loading_then_refuse_before_reserving() {
    let mut file = bytes();
    file[..4].copy_from_slice(b"OLD0");
    assert_eq!(archive::read(&file[..]).err(), Some(Failure::Format));
    let mut data = bytes();
    data[8..12].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(archive::read(&data[..]).err(), Some(Failure::Format));
    let mut big = bytes();
    big[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(archive::read(&big[..]).err(), Some(Failure::Capacity));
}

#[test]
fn given_a_short_writer_when_saving_then_the_old_session_remains_usable() {
    let s = recorded(2, &script());
    assert_eq!(s.save(&mut [0; 14][..]), Err(Failure::Io));
    assert_eq!(s.len(), 12);
}

#[test]
fn given_a_different_opening_when_comparing_the_log_then_step_zero_is_reported() {
    let actual = recorded(2, &script());
    let mut wrong = actual.log.clone();
    Arc::make_mut(&mut wrong.opening)[2] ^= 3;
    assert_eq!(
        wrong.compare(&actual, 0),
        Err(Failure::Diverged { step: 0 })
    );
}
#[test]
fn given_a_changed_midpoint_when_comparing_the_log_then_the_first_changed_entry_is_reported() {
    let actual = recorded(2, &script());
    let mut wrong = actual.log.clone();
    let step = &mut Arc::make_mut(&mut wrong.steps)[5];
    Arc::make_mut(&mut step.body)[0] ^= 1;
    assert_eq!(
        wrong.compare(&actual, 5),
        Err(Failure::Diverged { step: 6 })
    );
}
#[test]
fn given_an_impossible_fork_when_preparing_the_request_then_reject_before_execution() {
    let actual = recorded(2, &script());
    assert_eq!(actual.log.next(None, 13).err(), Some(Failure::Format));
    assert!(actual.log.next(None, 0).is_ok());
    assert!(actual.log.next(None, 1).is_ok());
    let first = recorded(0, &script()[..5]);
    let next = actual.log.next(Some(&first), 12).unwrap();
    assert_eq!(&next.call.fields[2..], &vector(1).0[1..]);
}

#[cfg(unix)]
#[test]
fn given_a_published_archive_when_another_writer_uses_its_name_then_the_original_survives() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("hc-recording-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("full.hcs");
    recorded(2, &script()).publish(&path).unwrap();
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(recorded(0, &script()[..5]).publish(&path), Err(Failure::Io));
    assert_eq!(std::fs::read(&path).unwrap(), bytes());
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
