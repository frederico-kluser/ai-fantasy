//! Fixed frame inputs and explicit clock readings. No GPU or driver is loaded.
use super::*;
use hermeneutic_memory::pressure::{Case, Supervisor};
use wire::{Packet, Peer};
pub(super) mod fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../memory/src/publication/vectors.rs"
    ));
}

pub(super) fn through(case: Case, n: u32) -> Supervisor {
    let mut supervisor = Supervisor::new(case);
    for (i, frame) in fixture::reference(128)[..n as usize].iter().enumerate() {
        let event = i as u32 + 1;
        let now = u64::from(event) * 100;
        assert_eq!(supervisor.grant(event, now), Ok(true));
        let bytes = frame.map(u32::to_le_bytes);
        let flat = bytes.as_flattened().try_into().unwrap();
        acknowledge(&mut supervisor, 128, event, flat, now + 50).unwrap();
    }
    supervisor
}

#[test]
fn given_pressure_when_a_corrupt_ack_claims_revision_three_then_keep_revision_two() {
    let mut state = through(Case::Control, 47);
    state.grant(48, 4800).unwrap();
    let mut frame = fixture::reference(128)[47].map(u32::to_le_bytes);
    frame[63][3] ^= 1;
    let flat = frame.as_flattened().try_into().unwrap();
    assert!(acknowledge(&mut state, 128, 48, flat, 4850).is_err());
    let report = state.report();
    assert_eq!((report.confirmed, report.root, report.revision), (47, 1, 2));
}

#[test]
fn given_pressure_when_the_ack_is_duplicated_out_of_order_or_late_then_stop_at_46() {
    let data = fixture::reference(128)[46].map(u32::to_le_bytes);
    let frame = data.as_flattened().try_into().unwrap();
    for (event, at) in [(0, 4710), (46, 4710), (48, 4710), (47, 104701)] {
        let mut state = through(Case::Control, 46);
        state.grant(47, 4700).unwrap();
        assert!(acknowledge(&mut state, 128, event, frame, at).is_err());
        assert_eq!(state.report().confirmed, 46);
    }
}

#[test]
fn given_pressure_when_the_worker_holds_47_then_only_the_marker_reaches_the_parent() {
    let mut bytes = Vec::new();
    let mut peer = Peer::new(Case::Frozen, &[][..], &mut bytes);
    assert!(!peer.act(Action::Ack(47, &[0; 256])));
    assert_eq!(bytes, [b'F', 47]);
}

#[test]
fn given_pressure_when_the_grant_does_not_match_the_event_then_no_command_escapes() {
    for bad in [&b"Y"[..], b"Y\x2e", b"Y\x30", b"?\x2f"] {
        let mut bytes = Vec::new();
        let mut peer = Peer::new(Case::Control, bad, &mut bytes);
        assert!(!peer.act(Action::Grant(47)));
        assert_eq!(bytes, [b'P', 47]);
    }
}

#[test]
fn given_pressure_when_a_packet_is_missing_or_malformed_then_never_acknowledge() {
    let job = publication(64).unwrap();
    for bytes in [&b"A\x01"[..], b"F", b"R\x01", b"P\x00", b"?\x02", b"D\x40"] {
        assert!(Packet::read(job, &mut &*bytes).is_err());
    }
}
