//! Only committed reference words, never a host execution of the kernel.
use super::{Error, Trial};
use crate::device::metal::runtime::capacity::HEADER;
mod fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../memory/src/capacity/vectors.rs"
    ));
}

fn reply(items: u32, limit: u32, tag: [u32; 3], ops: &[u32]) -> Vec<u8> {
    let mut bytes = tag.map(u32::to_le_bytes).as_flattened().to_vec();
    for &op in ops {
        let frame = fixture::reference(64, items, limit, op).map(u32::to_le_bytes);
        bytes.extend_from_slice(frame.as_flattened());
    }
    bytes
}

#[test]
fn given_a_refused_count_when_a_worker_appends_items_then_reject_the_entire_response() {
    let trial = Trial::new(3, 64).unwrap();
    let mut bytes = reply(65, 64, [0; 3], &[1]);
    assert!(trial.verify(&bytes).unwrap().contains("emitted=0"));
    bytes[HEADER + 32 * 4] ^= 1;
    assert_eq!(trial.verify(&bytes), Err(Error::Verification));
    bytes.extend([0; 512]);
    assert_eq!(trial.verify(&bytes), Err(Error::Verification));
}

#[test]
fn given_a_recovery_when_the_old_capacity_is_replayed_then_the_last_item_is_mandatory() {
    let trial = Trial::new(4, 64).unwrap();
    let mut bytes = reply(65, 65, [0; 3], &[1, 2]);
    assert!(trial.verify(&bytes).unwrap().contains("emitted=65"));
    bytes[HEADER + 512 + 96 * 4] ^= 1;
    assert_eq!(trial.verify(&bytes), Err(Error::Verification));
    assert_eq!(
        trial.verify(&reply(64, 64, [0; 3], &[1, 2])),
        Err(Error::Verification)
    );
}

#[test]
fn given_the_reduced_reading_when_a_worker_reports_device_loss_then_the_fault_is_distinct() {
    let trial = Trial::new(9, 64).unwrap();
    let valid = reply(64, 64, [5, 256, 255], &[1]);
    assert!(trial.verify(&valid).is_ok());
    assert_eq!(
        trial.verify(&reply(64, 64, [6, 0, 0], &[1])),
        Err(Error::Verification)
    );
    assert_eq!(
        trial.verify(&reply(64, 64, [5, 256, 255], &[1, 2])),
        Err(Error::Verification)
    );
}

#[test]
fn given_one_item_over_the_limit_when_reporting_then_keep_the_actual_demand_and_producer() {
    let trial = Trial::new(3, 64).unwrap();
    let message = trial.verify(&reply(65, 64, [0; 3], &[1])).unwrap();
    assert!(message.contains("requested_bytes=260 available_bytes=256"));
    assert!(message.contains("first_excess=3"));
}
