//! Fixed framing samples. No host implementation of the clock.
use super::*;
use crate::clock::Resolution;
use std::io::ErrorKind;

fn requests() -> (Event, Event) {
    let pending = Event {
        id: u64::MAX,
        actor: 4,
        phase: 5,
        resource: 6,
        priority: 7,
        start: 8,
        due: 18,
    };
    let done = Event {
        id: 8,
        due: 9,
        ..pending
    };
    (done, pending)
}

pub(crate) fn fixture() -> Journal {
    let seed = 0x1_0000_0001;
    let (done, pending) = requests();
    let command = Command {
        until: 10,
        events: vec![done, pending],
    };
    let tick = Tick {
        clock: Clock {
            now: 10,
            seed,
            cursor: 1 << 32,
            events: vec![pending],
        },
        resolved: vec![Resolution {
            event: done,
            granted: false,
            draw: 0x1122_3344,
        }],
        active: vec![u64::MAX],
        next: [10, 11, 12, 13],
    };
    Journal {
        origin: Clock {
            now: 2,
            seed,
            cursor: u32::MAX.into(),
            events: vec![],
        },
        records: vec![Record { command, tick }],
    }
}

fn sample() -> Vec<u8> {
    let mut data = Vec::new();
    fixture().save(&mut data).unwrap();
    data
}

fn reseal(bytes: &mut [u8]) {
    let (body, end) = bytes.split_at_mut(bytes.len() - 8);
    end.copy_from_slice(&wire::checksum(body).to_le_bytes());
}

#[test]
fn given_a_cut_when_encoded_then_commands_draws_and_pending_events_are_little_endian() {
    let bytes = sample();
    assert_eq!(bytes.len(), 285);
    assert_eq!(&bytes[..8], b"HCJ1LE\r\n");
    assert_eq!(&bytes[277..], &0x41e9_b426_c0b0_2791_u64.to_le_bytes());
    let saved = wire::parse(&bytes).unwrap();
    let journal = fixture();
    assert_eq!(saved.origin, journal.origin);
    assert_eq!(saved.records.len(), 1);
    assert_eq!(saved.records[0].0, journal.records()[0].command);
    assert_eq!(saved.records[0].1, wire::receipt(journal.latest()));
}

#[test]
fn given_a_damaged_payload_when_read_then_stop_before_replay() {
    let mut bytes = sample();
    bytes[210] ^= 1;
    assert_eq!(wire::parse(&bytes).unwrap_err(), JournalError::Format);
}

#[test]
fn given_a_truncated_file_when_read_then_stop_before_replay() {
    assert_eq!(
        wire::parse(&sample()[..276]).unwrap_err(),
        JournalError::Format
    );
}

#[test]
fn given_an_unknown_version_when_resealed_then_reject_it() {
    let mut bytes = sample();
    bytes[3] = b'2';
    reseal(&mut bytes);
    assert_eq!(wire::parse(&bytes).unwrap_err(), JournalError::Format);
}

#[test]
fn given_trailing_content_when_resealed_then_require_exact_consumption() {
    let mut bytes = sample();
    bytes.push(0);
    reseal(&mut bytes);
    assert_eq!(wire::parse(&bytes).unwrap_err(), JournalError::Format);
}

#[test]
fn given_an_excessive_record_count_when_resealed_then_stop_before_allocating() {
    let mut bytes = sample();
    bytes[32..36].copy_from_slice(&u32::MAX.to_le_bytes());
    reseal(&mut bytes);
    assert_eq!(wire::parse(&bytes).unwrap_err(), JournalError::Format);
}

#[test]
fn given_extra_events_when_resealed_then_enforce_the_clock_limit() {
    let mut bytes = sample();
    bytes[44..48].copy_from_slice(&17_u32.to_le_bytes());
    reseal(&mut bytes);
    assert_eq!(wire::parse(&bytes).unwrap_err(), JournalError::Format);
}

#[test]
fn given_a_full_journal_when_extending_then_stop_before_submission() {
    let mut journal = fixture();
    let existing = journal.records[0].clone();
    journal.records.resize(MAX_RECORDS, existing.clone());
    assert_eq!(journal.request(&existing.command), Err(JournalError::Full));
}

#[test]
fn given_one_pending_and_sixteen_new_requests_when_extending_then_preserve_the_cut() {
    let journal = fixture();
    let events = vec![journal.latest().clock.events[0]; 16];
    let command = Command { until: 21, events };
    assert_eq!(
        journal.request(&command),
        Err(JournalError::Clock(ClockError::Transport(
            crate::Error::Shape
        )))
    );
    assert_eq!(journal, fixture());
}

#[test]
fn given_a_short_writer_when_saving_then_report_partial_output() {
    let mut bytes = [0; 17];
    assert_eq!(
        fixture().save(&mut bytes[..]),
        Err(JournalError::Io(ErrorKind::WriteZero))
    );
    assert_eq!(bytes, sample()[..17]);
}

#[cfg(unix)]
#[test]
fn given_a_failed_stage_when_publishing_then_keep_only_the_last_good_generation() {
    use std::fs;
    let dir = std::env::temp_dir().join(format!("hc-journal-stage-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let first = dir.join("1");
    assert_eq!(fixture().publish(&first), Ok(1));
    let result = crate::checkpoint::persist(&dir.join("2"), |file| {
        file.write_all(&sample()[..17])?;
        Err(JournalError::Io(ErrorKind::StorageFull))
    });
    assert_eq!(result, Err(JournalError::Io(ErrorKind::StorageFull)));
    assert_eq!(fs::read(&first).unwrap(), sample());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_file(first).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn given_no_cut_when_resealed_then_never_return_an_empty_journal() {
    let mut bytes = sample();
    bytes.truncate(44);
    bytes[32..36].copy_from_slice(&0_u32.to_le_bytes());
    reseal(&mut bytes);
    assert_eq!(wire::parse(&bytes).unwrap_err(), JournalError::Format);
}

#[test]
fn given_a_huge_receipt_when_resealed_then_reject_the_length_before_slicing() {
    let mut bytes = sample();
    bytes[128..132].copy_from_slice(&u32::MAX.to_le_bytes());
    reseal(&mut bytes);
    assert_eq!(wire::parse(&bytes).unwrap_err(), JournalError::Format);
}

#[test]
fn given_an_incomplete_receipt_when_resealed_then_reject_the_cut() {
    let mut bytes = sample();
    bytes.truncate(284);
    reseal(&mut bytes);
    assert_eq!(wire::parse(&bytes).unwrap_err(), JournalError::Format);
}

#[test]
fn given_an_oversized_input_when_read_then_limit_the_reader_before_parsing() {
    let mut source = io::repeat(0).take(wire::MAX_BYTES as u64 + 20);
    assert_eq!(wire::read(&mut source).unwrap_err(), JournalError::Format);
    assert_eq!(source.limit(), 19);
}

#[test]
fn given_failed_flush_when_saving_then_do_not_acknowledge_it() {
    struct LateFailure;
    impl Write for LateFailure {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            Ok(data.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(ErrorKind::StorageFull.into())
        }
    }
    assert_eq!(
        fixture().save(LateFailure),
        Err(JournalError::Io(ErrorKind::StorageFull))
    );
}

#[test]
fn given_a_fork_when_reading_a_prefix_then_exclude_unconfirmed_or_empty_cuts() {
    let mut j = fixture();
    j.records.push(j.records[0].clone());
    assert_eq!(j.prefix(1), Some(fixture()));
    assert_eq!(j.prefix(0), None);
    assert_eq!(j.prefix(3), None);
    assert_eq!(j.revision(), 2);
}

// Cross-module framing tests provide fixed records, without running a clock.
pub(crate) fn with_records(origin: Clock, records: Vec<Record>) -> Journal {
    Journal { origin, records }
}
