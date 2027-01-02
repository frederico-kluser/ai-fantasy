//! Archive boundary and offline admission checks.
use super::*;

#[test]
fn given_a_trusted_origin_when_round_tripped_then_bind_the_whole_command_stream() {
    let ledger = pickup::paid();
    let clock = agenda();
    let o = origin(&ledger, &clock);
    let bytes = storage::origin(o).unwrap();
    let commands = [
        advance(14, Filter::First),
        advance(15, Filter::Actor(7)),
        advance(17, Filter::Event(KEY.id)),
        advance(18, Filter::None),
        command(4, &[30, 7]),
        command(3, &[5, 11, 16, 20]),
        report(DOOR),
        command(5, &[]),
    ];
    let history = storage::pack(&bytes, &commands);
    assert_eq!(storage::parse(&bytes, &history).unwrap(), commands);
    let other = storage::origin(Origin { pass: None, ..o }).unwrap();
    assert_eq!(storage::parse(&other, &history), Err(Reply));
    assert_eq!(storage::parse(&bytes, &history[1..]), Err(Reply));
    assert_eq!(storage::parse(&bytes, &history[..5]), Err(Reply));
    let changed = storage::origin(Origin {
        control: Control::Engine,
        ..o
    })
    .unwrap();
    assert_eq!(storage::parse(&changed, &history), Err(Reply));
}

#[test]
fn given_resealed_private_commands_when_loaded_then_prevent_internal_steps() {
    let a = storage::pack(&[], &[G]);
    assert_eq!(storage::parse(&[], &a), Err(Reply));
    let b = storage::pack(&[], &[command(5, &[3])]);
    assert_eq!(storage::parse(&[], &b), Err(Reply));
    let c = storage::pack(&[], &[command(1, &[10, 5])]);
    assert_eq!(storage::parse(&[], &c), Err(Reply));
    let d = storage::pack(&[], &[[5; 10]; 65]);
    assert_eq!(storage::parse(&[], &d), Err(Reply));
    let e = storage::pack(&[], &[command(5, &[]); 64]);
    assert_eq!(storage::parse(&[], &e).unwrap().len(), 64);
}

#[test]
fn given_a_full_agenda_when_encoded_then_leave_two_slots_for_the_trip() {
    let ledger = pickup::paid();
    let mut clock = agenda();
    clock.events = vec![local(); 62];
    assert!(storage::origin(origin(&ledger, &clock)).is_ok());
    clock.events.push(local());
    assert_eq!(A.request(&clock, G).len(), 685);
    assert_eq!(storage::origin(origin(&ledger, &clock)), Err(FULL));
}

fn session() -> Session<'static> {
    let ledger = pickup::paid();
    let clock = agenda();
    let o = origin(&ledger, &clock);
    let map = WorldMap::import(&[3, 11], &[], &[], o.map.scenario()).unwrap();
    Session {
        origin: storage::origin(o).unwrap(),
        map,
        ledger,
        clock,
        frame: A,
        next: [1, 2, 3, 4],
        commands: vec![],
        resolved: vec![],
        receipt: None,
        review: None,
        resumed: None,
    }
}

// Isolate admission of a recorded door receipt. The small ledger is unrelated
// to the day-fifteen order, so an admissible origin must still fail downstream.
impl Session<'static> {
    pub(crate) fn recorded_door(receipt: Receipt, pass_until: Option<u32>) -> Self {
        let mut s = session();
        let pass = pass_until.map(|until| Reservation { until, ..PASS });
        let o = Origin {
            pass,
            ..origin(&s.ledger, &s.clock)
        };
        s.origin = storage::origin(o).unwrap();
        s.frame = CLOSED;
        s.frame.0[16] = pass.map_or(0, |p| p.id);
        s.frame.0[17] = pass.map_or(0, |p| p.until);
        s.receipt = Some(receipt);
        s
    }
}

#[test]
fn given_a_frozen_session_when_read_then_preserve_the_opaque_state() {
    let s = session();
    assert_eq!(s.parent(), None);
    assert_eq!(s.pending().unwrap().key(), KEY);
    assert_eq!(s.revision(), 9);
    assert_eq!(s.clock(), &agenda());
    assert_eq!(s.next_draw(), [1, 2, 3, 4]);
    assert_eq!(s.ledger(), &pickup::paid());
    assert_eq!(s.receipt(), None);
    assert_eq!(s.review(), None);
    assert_eq!(s.resumed(), None);
    assert_eq!(s.resolutions(), &[]);
    assert_eq!(storage::parse(&s.origin, &s.save()), Ok(vec![]));
    assert_eq!(format!("{s:?}"), "Session { .. }");
}

#[test]
fn given_invalid_geometry_when_requested_then_no_device_or_publication() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    let mut s = session();
    let before = s.clone();
    let gate = Lock {
        by: 5,
        place: 11,
        from: 13,
        through: 17,
    };
    assert!(s.advance(&gpu, 14, Filter::First, 1).is_err());
    assert!(s.reply(&gpu, DOOR, 1).is_err());
    assert!(s.fork(&gpu, 5, 1).is_err());
    assert!(s.follow(&gpu, 1).is_err());
    assert!(s.lock(&gpu, gate, 1).is_err());
    assert!(s.observe(&gpu, 11, 1).is_err());
    assert!(s.observe(&gpu, 101, 1).is_err());
    let source = origin(&s.ledger, &s.clock);
    assert!(Session::open(&gpu, source, 1).is_err());
    assert!(Session::reopen(&gpu, source, &s.save(), 1).is_err());
    assert_eq!(s, before);
}

#[test]
fn given_access_findings_when_decoded_then_keep_distinct_observations() {
    let mut f = CLOSED;
    f.0[24] = 1;
    assert_eq!(f.finding(), Ok(Finding::Collected));
    f.0[24] = 2;
    assert_eq!(f.finding(), Ok(Finding::Obstacle));
    f.0[24] = 4;
    assert_eq!(f.finding(), Ok(Finding::Expired));
    f.0[24] = 5;
    assert_eq!(f.finding(), Ok(Finding::Contested));
    f.0[24] = 6;
    assert_eq!(f.finding(), Err(Reply));
}

#[test]
fn given_an_almost_full_stream_when_paused_then_keep_space_for_the_result() {
    assert_eq!(storage::reserve(61, Effect::Cut), Ok(()));
    assert_eq!(storage::reserve(62, Effect::Still), Err(FULL));
    assert_eq!(storage::reserve(62, Effect::Cut), Err(FULL));
    assert_eq!(storage::reserve(62, Effect::Walk), Ok(()));
    assert_eq!(storage::reserve(63, Effect::Walk), Err(FULL));
    assert_eq!(storage::reserve(63, Effect::Retry), Ok(()));
    assert_eq!(storage::reserve(63, Effect::Eat), Ok(()));
    assert_eq!(storage::reserve(64, Effect::Retry), Err(FULL));
}

#[test]
fn given_a_mislabeled_end_when_decoded_then_refuse_the_change() {
    let mut arrival = packet(ARRIVAL, &POST);
    arrival[38] = 1;
    assert_eq!(decode(A, report(DOOR), &arrival), Err(Reply));
    let mut w = packet(CLOSED, &COLLECT);
    w[38] = 0;
    assert_eq!(decode(ARRIVAL, G, &w), Err(Reply));
    let mut done = CLOSED;
    done.0[6] = 11;
    done.0[21] = 18;
    done.0[35] = 3;
    assert_eq!(
        decode(done, command(5, &[]), &packet(done, &[4, 18, 3, 9])),
        Err(Reply)
    );
}

impl Session<'static> {
    pub(crate) fn recorded_open() -> Self {
        session()
    }
}
