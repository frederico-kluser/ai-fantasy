use super::*;
fn subject() -> Gpu {
    Gpu {
        worker: "/no-such-worker".into(),
        root: ".".into(),
        image: image(),
        selection: Selection::Reference,
        cache: None,
    }
}
fn encoded_founding() -> Vec<u8> {
    let mut bytes = Vec::new();
    year().village(0).unwrap().save(&mut bytes).unwrap();
    bytes
}
#[test]
fn given_a_set_of_saved_villages_when_opening_then_validate_every_header_before_submission() {
    let gpu = subject();
    let bytes = encoded_founding();
    let mut damaged = bytes.clone();
    damaged[0] ^= 1;
    assert_eq!(
        gpu.reopen_villages(&mut [bytes.as_slice(), &damaged], 128)
            .unwrap_err(),
        Error::Archive
    );
    assert_eq!(
        gpu.reopen_villages(&mut [bytes.as_slice(), &bytes[..16]], 64)
            .unwrap_err(),
        Error::Archive
    );
    assert_eq!(
        gpu.reopen_villages(&mut [bytes.as_slice(); 2], 64)
            .unwrap_err(),
        Error::Worker
    );
}
#[test]
fn given_a_batch_outside_the_memory_contract_when_reopening_then_no_reader_is_touched() {
    let gpu = subject();
    let mut inputs = [b"unread".as_slice(); 65];
    assert_eq!(
        gpu.reopen_villages(&mut inputs, 128).unwrap_err(),
        Error::Shape
    );
    assert_eq!(inputs, [b"unread".as_slice(); 65]);
    assert_eq!(
        gpu.reopen_villages(&mut inputs[..0], 128).unwrap_err(),
        Error::Shape
    );
    assert_eq!(
        gpu.reopen_villages(&mut inputs[..1], 32).unwrap_err(),
        Error::Shape
    );
    assert_eq!(inputs[0], b"unread");
}
#[cfg(unix)]
#[test]
fn given_a_saved_village_when_republishing_then_previous_bytes_and_privacy_survive() {
    use std::os::unix::fs::PermissionsExt;
    let dest = std::env::temp_dir().join(format!("hc-village-{}-private", std::process::id()));
    std::fs::create_dir(&dest).unwrap();
    let path = dest.join("data.hcv");
    let result = year();
    let v = result.village(0).unwrap();
    v.publish(&path).unwrap();
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        v.publish(&path).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    assert_eq!(std::fs::read(&path).unwrap(), encoded_founding());
    assert_eq!(std::fs::read_dir(&dest).unwrap().count(), 1);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dest).unwrap();
}
#[cfg(unix)]
#[test]
fn given_two_writers_in_the_same_process_when_publishing_then_each_has_a_private_stage() {
    use std::{fs, io};
    let root = std::env::temp_dir().join(format!("hc-checkpoint-{}-nest", std::process::id()));
    fs::create_dir(&root).unwrap();
    let second = root.join("two.hcv");
    let first = root.join("one.hcv");
    let output = year();
    let v = output.village(0).unwrap();
    crate::checkpoint::persist(&first, |file| -> io::Result<()> {
        v.publish(&second)?;
        assert!(!first.exists());
        v.save(file)
    })
    .unwrap();
    assert_eq!(fs::read(&first).unwrap(), fs::read(&second).unwrap());
    assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
    fs::remove_file(first).unwrap();
    fs::remove_file(second).unwrap();
    fs::remove_dir(root).unwrap();
}
#[cfg(unix)]
#[test]
fn given_a_partial_write_when_publishing_then_no_bytes_become_visible_or_remain_staged() {
    use std::{fs, io};
    let root = std::env::temp_dir().join(format!("hc-checkpoint-{}-error", std::process::id()));
    fs::create_dir(&root).unwrap();
    let result = crate::checkpoint::persist(&root.join("incomplete"), |file| -> io::Result<()> {
        file.write_all(b"prefix")?;
        Err(io::Error::from(io::ErrorKind::WriteZero))
    });
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::WriteZero);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    fs::remove_dir(root).unwrap();
}

fn local() -> crate::LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    crate::LocalGpu::open("/no-such-worker", root).unwrap()
}

#[test]
fn given_local_villages_when_the_worker_is_absent_then_no_archive_is_trusted() {
    let gpu = local();
    let bytes = encoded_founding();
    assert_eq!(
        gpu.reopen(bytes.as_slice(), 128).unwrap_err(),
        Error::Worker
    );
}

#[test]
fn given_local_villages_when_the_batch_is_oversized_then_no_plan_is_submitted() {
    let out = year();
    let plan = out.village(0).unwrap().plan();
    assert_eq!(local().villages(&[plan; 65], 64).unwrap_err(), Error::Shape);
}

#[test]
fn given_local_villages_when_the_last_archive_is_short_then_the_batch_fails_before_replay() {
    let bytes = encoded_founding();
    let mut inputs = [bytes.as_slice(), &bytes[..16]];
    assert_eq!(
        local().reopen_villages(&mut inputs, 128).unwrap_err(),
        Error::Archive
    );
}

#[test]
fn given_local_villages_when_the_last_target_rewinds_then_no_world_advances() {
    let out = year();
    let v = out.village(0).unwrap();
    assert_eq!(
        local().advance(&[(v, 365), (v, 0)], 128).unwrap_err(),
        Error::Shape
    );
}

#[test]
fn given_a_local_village_frame_when_a_row_is_incomplete_then_no_rows_are_published() {
    let bytes = year().into_bytes();
    let mut mixed = bytes.clone();
    mixed.extend_from_slice(&bytes);
    mixed[bytes.len() + 43 * 4] = 0;
    assert_eq!(
        crate::village::VillageBatch::checked(Mode::Village, 2, mixed).unwrap_err(),
        Error::Reply
    );
    assert_eq!(
        crate::village::VillageBatch::checked(Mode::Village, 2, bytes).unwrap_err(),
        Error::Reply
    );
}

#[test]
fn given_a_local_advance_when_reading_then_only_the_new_revision_is_visible() {
    let mut bytes = vec![0; 4 * Mode::Village.stride()];
    bytes.extend_from_slice(&year().into_bytes());
    let batch = crate::village::VillageBatch::checked(Mode::Advance, 1, bytes).unwrap();
    assert_eq!(batch.count(), 1);
    assert_eq!(batch.village(0).unwrap().living(), 98);
    assert!(batch.village(usize::MAX).is_none());
}

#[test]
fn given_a_local_advance_when_packing_then_the_complete_prior_precedes_the_new_plan() {
    let out = year();
    let prior = out.village(0).unwrap();
    let rows = crate::village::advancing(&[(prior, 181)]).unwrap();
    let input = super::advance_input(&rows, 128).unwrap();
    let n = Mode::Village.stride() * 4;
    assert_eq!(input.len(), n + 96);
    assert_eq!(&input[..n], out.record(0).unwrap().0);
    assert_eq!(&input[n..n + 16], &input[64..80]);
    assert_eq!(&input[n + 16..n + 20], &181_u32.to_le_bytes());
    assert_eq!(&input[n + 20..], &input[84..160]);
}

#[test]
fn given_a_private_batch_when_logging_then_only_the_village_count_is_visible() {
    let batch =
        crate::village::VillageBatch::checked(Mode::Village, 1, year().into_bytes()).unwrap();
    assert!(format!("{batch:?}") == "VillageBatch { count: 1 }");
}
