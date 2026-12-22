//! Assert timeout handling using disconnected and already populated queues.

use super::*;

#[test]
fn given_a_new_reader_when_measuring_then_the_first_query_has_a_bounded_wait() {
    assert_eq!(budget(8, None), Duration::from_micros(175_000));
}

#[test]
fn given_a_normal_poll_when_the_last_request_was_100_ms_ago_then_only_125_ms_remain() {
    assert_eq!(
        budget(110_000, Some(10_000)),
        Duration::from_micros(125_000)
    );
}

#[test]
fn given_a_late_poll_when_no_time_remains_then_the_query_is_not_started() {
    assert!(budget(250_001, Some(1)).is_zero());
}

fn separated() -> (Sampler, Receiver<Request>, SyncSender<Reply>) {
    let (requests, inbox) = mpsc::sync_channel(1);
    let (tx, responses) = mpsc::sync_channel(1);
    let sampler = Sampler {
        epoch: Instant::now(),
        last: None,
        requests,
        responses,
        finished: mpsc::sync_channel(1).1,
        closed: false,
    };
    (sampler, inbox, tx)
}

#[test]
fn given_a_dead_reader_when_submitting_then_the_deadline_fault_is_latched() {
    let (mut sampler, inbox, _tx) = separated();
    drop(inbox);

    assert_eq!(sampler.read(None), Err(Sensor::Deadline));
    assert!(sampler.closed);
}

#[test]
fn given_a_disconnected_response_channel_when_reading_then_the_supervisor_closes() {
    let (mut sampler, _inbox, tx) = separated();
    drop(tx);

    assert_eq!(sampler.read(None), Err(Sensor::Deadline));
    assert!(sampler.closed);
}

#[test]
fn given_a_closed_reader_when_a_late_response_arrives_then_it_stays_closed() {
    let (mut sampler, inbox, tx) = separated();
    sampler.closed = true;
    tx.send(Err(Sensor::Scope)).unwrap();

    assert_eq!(sampler.read(None), Err(Sensor::Deadline));
    assert!(inbox.try_recv().is_err());
}

#[test]
fn given_a_reported_sensor_failure_when_receiving_then_its_cause_is_preserved() {
    let (mut sampler, _inbox, tx) = separated();
    tx.send(Err(Sensor::Device)).unwrap();

    assert_eq!(sampler.read(None), Err(Sensor::Device));
}

#[test]
fn given_a_command_that_does_not_exist_when_selecting_then_the_driver_is_unavailable() {
    assert_eq!(query("/dev/null/missing", &[]), Err(Error::Unavailable));
}

#[test]
fn given_a_permission_failure_when_querying_then_it_is_distinct_from_a_missing_driver() {
    assert_eq!(command_error(Some(4)), Error::Permission);
    assert_eq!(command_error(Some(9)), Error::Unavailable);
    assert_eq!(command_error(Some(6)), Error::NoDevice);
    assert_eq!(command_error(None), Error::Inventory);
}

#[test]
fn given_a_disconnected_sensor_when_closing_then_the_release_cannot_be_assumed() {
    let (sampler, _rx, _tx) = separated();
    assert_eq!(sampler.close(), Err(Sensor::Deadline));
}

#[test]
fn given_a_shutdown_error_when_closing_then_the_profile_is_not_authorized() {
    let (mut sampler, _rx, _tx) = separated();
    let (signal, finished) = mpsc::sync_channel(1);
    sampler.finished = finished;
    signal.send(Err(Sensor::Device)).unwrap();
    assert_eq!(sampler.close(), Err(Sensor::Device));
}

#[test]
fn given_an_acknowledged_shutdown_when_closing_then_the_request_channel_is_closed() {
    let (mut sampler, inbox, _tx) = separated();
    let (signal, finished) = mpsc::sync_channel(1);
    sampler.finished = finished;
    signal.send(Ok(())).unwrap();

    assert_eq!(sampler.close(), Ok(()));
    assert_eq!(inbox.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}
