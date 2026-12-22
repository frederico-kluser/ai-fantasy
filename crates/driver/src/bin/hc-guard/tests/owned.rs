//! A local pipe reader stands in for an idle child. No service manager,
//! graphics card, shell, network, wall-clock measurement or PID lookup.

use super::*;

fn blocked() -> Owned {
    let child = Command::new("git")
        .arg("stripspace")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    Owned {
        child,
        attempt: 2,
        reaped: false,
    }
}

fn host_with_worker() -> Linux {
    let mut host = Linux::new().unwrap();
    host.live = Some(blocked());
    host
}

#[test]
fn given_an_old_stop_order_when_the_current_attempt_is_live_then_the_current_child_is_untouched() {
    let mut host = host_with_worker();
    let before = host.live.as_ref().unwrap().child.id();
    let result = host.stop(1, true);

    assert!(matches!(result, Err(Failure::Stop)));
    assert_eq!(host.live.as_ref().unwrap().child.id(), before);
    assert_eq!(host.live.as_mut().unwrap().child.try_wait().unwrap(), None);
}

#[test]
fn given_an_existing_worker_when_trying_to_spawn_again_then_the_second_start_is_refused() {
    assert_eq!(host_with_worker().spawn(3), Err(Failure::Spawn));
}

#[test]
fn given_a_normal_stop_when_a_pipe_reader_is_owned_then_eof_ends_it_cleanly() {
    let mut owned = blocked();
    owned.signal(false).unwrap();
    let status = owned.child.wait().unwrap();

    assert!(status.success());
}

#[test]
fn given_a_critical_stop_when_two_children_exist_then_the_other_one_stays_alive() {
    let mut owned = blocked();
    let mut other = blocked();
    owned.signal(true).unwrap();

    assert!(!owned.child.wait().unwrap().success());
    assert_eq!(other.child.try_wait().unwrap(), None);
}

#[test]
fn given_an_owned_pid_when_building_the_reference_then_only_that_child_is_measured() {
    let owned = blocked();
    let meter = Worker::of(&owned.child, 2);

    assert_ne!(meter, Worker::of(&blocked().child, 2));
    assert_eq!(
        Worker::scope(2),
        format!("hc-probe-{}-2.scope", std::process::id())
    );
}

#[test]
fn given_no_worker_when_requesting_a_profile_then_no_private_handoff_occurs() {
    let id = LocalId::parse("GPU-11111111-1111-1111-1111-111111111111").unwrap();
    let mut host = Linux::for_device(id).unwrap();

    assert_eq!(host.request(id), Err(Error::Protocol));
    assert_eq!(host.reply(), Some(Err(Error::Protocol)));
}

#[test]
fn given_an_empty_worker_channel_when_polling_then_wait_only_while_connected() {
    let mut host = Linux::new().unwrap();
    let (sender, inbox) = mpsc::sync_channel(1);
    host.inbox = Some(inbox);
    assert_eq!(host.reply(), None);
    drop(sender);
    assert_eq!(host.reply(), Some(Err(Error::Protocol)));
}

#[test]
fn given_the_worker_cannot_reply_when_receiving_then_device_faults_keep_their_type() {
    let mut host = Linux::new().unwrap();
    let (sender, inbox) = mpsc::sync_channel(1);
    sender.send(Err(Error::Limits)).unwrap();
    host.inbox = Some(inbox);
    assert_eq!(host.reply(), Some(Err(Error::Limits)));
}
