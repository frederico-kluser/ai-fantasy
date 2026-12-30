//! The pipe and clock are scripted. No live driver or wall-clock deadlines.
use super::*;
use crate::device::pressure::tests::fixture;
use std::cell::Cell;

#[test]
fn given_pressure_when_a_byte_follows_the_frozen_marker_then_even_a_partial_ack_fails() {
    let mut bytes = &b"F\x2fA"[..];
    let (tx, rx) = mpsc::sync_channel(3);
    stream(&mut bytes, publication(64).unwrap(), tx);
    assert!(matches!(rx.try_recv(), Ok(Ok(Packet::Frozen))));
    assert!(matches!(rx.try_recv(), Ok(Err(Error::Protocol))));
}

#[test]
fn given_pressure_when_the_monitor_is_lost_then_command_47_never_leaves_the_parent() {
    let mut trial = Trial::new(Case::Control, || false, || 4700);
    trial.state = super::super::tests::through(Case::Control, 46);
    let (tx, rx) = mpsc::sync_channel(2);
    tx.send(Ok(Packet::Grant(47))).unwrap();
    let mut commands = Vec::new();
    assert_eq!(
        trial.command(&rx, &mut commands, publication(128).unwrap(), 47),
        Err(Cause::Monitor)
    );
    assert!(commands.is_empty());
    assert_eq!(trial.state.report().sent, 46);
}

fn checkpoint(event: u32, data: &[u32; 64]) -> Packet {
    let bytes = data.map(u32::to_le_bytes);
    Packet::Ack(event, bytes.as_flattened().try_into().unwrap())
}

fn interrupted(case: Case, count: u32) {
    let time = Cell::new(0u64);
    let mut trial = Trial::new(case, || true, || time.get());
    let (tx, rx) = mpsc::sync_channel(2);
    let job = publication(128).unwrap();
    let mut commands = Vec::new();
    for (i, frame) in fixture::reference(128)[..count as usize].iter().enumerate() {
        let event = i as u32 + 1;
        time.set(u64::from(event) * 100);
        tx.send(Ok(Packet::Grant(event))).unwrap();
        tx.send(Ok(checkpoint(event, frame))).unwrap();
        assert_eq!(trial.command(&rx, &mut commands, job, event), Ok(true));
    }
    tx.send(Ok(Packet::Grant(count + 1))).unwrap();
    assert_eq!(trial.command(&rx, &mut commands, job, count + 1), Ok(false));
    assert_eq!(commands.len(), 2 * (count as usize + 1));
    assert_eq!(&commands[commands.len() - 2..], &[b'N', count as u8 + 1]);
    tx.send(Ok(Packet::Done(count, None))).unwrap();
    assert!(trial.done(&rx, job).unwrap().is_none());
    assert_eq!(
        trial.state.finish(time.get() + 5, false).unwrap().revision,
        2
    );
}

#[test]
fn given_pressure_when_the_gate_closes_then_denial_and_clean_exit_are_distinct() {
    interrupted(Case::Vram, 46);
    interrupted(Case::Ram, 47);
}

#[test]
fn given_pressure_when_worker_exit_is_reported_then_only_the_requested_status_is_valid() {
    assert_eq!(check_exit(ExitStatus::from_raw(0), false), Ok(()));
    assert_eq!(check_exit(ExitStatus::from_raw(0), true), Err(Cause::Exit));
    assert_eq!(check_exit(ExitStatus::from_raw(9), true), Ok(()));
    assert_eq!(check_exit(ExitStatus::from_raw(9), false), Err(Cause::Exit));
    assert_eq!(check_exit(ExitStatus::from_raw(15), true), Err(Cause::Exit));
}
