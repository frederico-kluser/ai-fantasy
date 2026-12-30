//! The opt-in never yields a reference receipt, including on the reference card.

use super::*;
use crate::device::profile::prepare_local;
use hermeneutic_schema::batch::Mode;

fn local_driver() -> Driver {
    Driver {
        list: vec![Adapter::Nvidia {
            id: id(7),
            device: 3,
            eligible: false,
        }],
        ..Driver::default()
    }
}

fn local_frame() -> Vec<u8> {
    let (profile, _) = prepare_local(&local_driver(), id(7), 1).unwrap();
    let mut bytes = Vec::new();
    Profile::send(Ok(profile), &mut bytes).unwrap();
    bytes
}

#[test]
fn given_mixed_architectures_when_resolving_locally_then_only_the_exact_target_is_eligible() {
    let text = format!("{}, 9.0\n{}, 8.9\n{}, 8.6", uuid(1), uuid(2), uuid(3));
    assert_eq!(from_local_inventory(&text), Ok(id(2)));
}

#[test]
fn given_only_a_newer_architecture_when_resolving_locally_then_no_fallback_is_allowed() {
    let text = format!("{}, 9.0", uuid(1));
    assert_eq!(from_local_inventory(&text), Err(Error::Capability));
}

#[test]
fn given_a_malformed_architecture_when_resolving_locally_then_the_snapshot_is_invalid() {
    let text = format!("{}, 8.9\n{}, 8.9, other", uuid(1), uuid(2));
    assert_eq!(from_local_inventory(&text), Err(Error::Inventory));
}

#[test]
fn given_a_padded_minor_when_resolving_locally_then_it_is_not_the_target_architecture() {
    let text = format!("{}, 8.09", uuid(1));
    assert_eq!(from_local_inventory(&text), Err(Error::Inventory));
}

#[test]
fn given_multiple_compatible_cards_when_resolving_locally_then_no_ordinal_is_preferred() {
    let text = format!("{}, 8.9\n{}, 8.9", uuid(1), uuid(2));
    assert_eq!(from_local_inventory(&text), Err(Error::Ambiguous));
}

#[test]
fn given_duplicate_ids_across_architectures_when_resolving_locally_then_the_snapshot_is_invalid() {
    let text = format!("{}, 8.9\n{}, 8.6", uuid(1), uuid(1));
    assert_eq!(from_local_inventory(&text), Err(Error::Duplicate));
}

#[test]
fn given_another_model_when_preparing_then_only_a_local_batch_can_use_the_card() {
    let api = local_driver();
    assert_eq!(verify(&api, id(7), 1), Err(Error::Model));
    let (profile, ordinal) = prepare_local(&api, id(7), 1).unwrap();
    assert_eq!(ordinal, 3);
    let batch = probe::Batch::new(Mode::ALL[0], 1, 64).unwrap();
    assert!(profile.allows(probe::Job::Batch(batch)));
    assert!(!profile.allows(probe::Job::Load));
}

#[test]
fn given_a_reference_card_when_preparing_locally_then_the_report_is_explicitly_anonymous() {
    let api = Driver {
        list: vec![cuda(2)],
        ..Driver::default()
    };
    let (profile, _) = prepare_local(&api, id(2), 0).unwrap();
    let report = profile.to_string();
    assert!(report.starts_with("model=local-nvidia acceptance=false cc=8.9 "));
    assert!(!report.contains("RTX4070Laptop"));
    assert!(!report.contains("GPU-"));
}

#[test]
fn given_a_different_visible_card_when_preparing_locally_then_the_uuid_must_match() {
    assert_eq!(
        prepare_local(&local_driver(), id(2), 1),
        Err(Error::UnknownSelector)
    );
}

#[test]
fn given_a_second_eligible_card_when_rechecking_locally_then_ambiguity_fails_closed() {
    assert_eq!(
        prepare_local(&Driver::default(), id(1), 0),
        Err(Error::Ambiguous)
    );
}

#[test]
fn given_a_changed_architecture_when_rechecking_locally_then_compute_must_still_match() {
    let mut api = local_driver();
    api.result.compute.minor = 6;
    assert_eq!(prepare_local(&api, id(7), 1), Err(Error::Capability));
}

#[test]
fn given_insufficient_memory_when_rechecking_locally_then_the_floor_still_applies() {
    let mut api = local_driver();
    api.result.bytes = 2576 * MIB - 1;
    assert_eq!(prepare_local(&api, id(7), 1), Err(Error::Memory));
}

#[test]
fn given_a_short_block_when_rechecking_locally_then_launch_limits_still_apply() {
    let mut api = local_driver();
    api.result.limits.block[0] = 255;
    assert_eq!(prepare_local(&api, id(7), 1), Err(Error::Limits));
}

#[test]
fn given_an_active_context_when_rechecking_locally_then_the_worker_cannot_proceed() {
    let api = Driver {
        active: true,
        ..local_driver()
    };
    assert_eq!(prepare_local(&api, id(7), 1), Err(Error::Context));
}

#[test]
fn given_a_local_frame_when_read_as_reference_then_it_cannot_authorize() {
    let bytes = local_frame();
    assert_eq!(bytes.len(), 136);
    assert_eq!(&bytes[..8], &17u64.to_le_bytes());
    assert_eq!(Profile::receive(bytes.as_slice()), Err(Error::Protocol));
    assert_eq!(
        Profile::receive_local(bytes.as_slice()),
        Ok(prepare_local(&local_driver(), id(7), 1).unwrap().0)
    );
}

#[test]
fn given_a_reference_frame_when_read_as_local_then_it_cannot_authorize() {
    let bytes = frame();
    assert_eq!(&bytes[..8], &0u64.to_le_bytes());
    assert_eq!(
        Profile::receive_local(bytes.as_slice()),
        Err(Error::Protocol)
    );
}

#[test]
fn given_a_local_frame_with_modified_limits_when_decoding_then_the_measurements_are_rechecked() {
    let mut bytes = local_frame();
    bytes[56..64].fill(0);
    assert_eq!(Profile::receive_local(bytes.as_slice()), Err(Error::Limits));
}
