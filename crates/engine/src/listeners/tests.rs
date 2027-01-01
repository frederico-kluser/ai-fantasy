//! Offline wire fixtures. No search, draw or acoustic rule runs on the host.
use super::*;
use crate::{
    scene::{Tone, Topic, Volume},
    world_map::{Route, Scenario},
};

const SPEECH: Speech = Speech {
    fact: 23,
    tick: 77,
    author: 0,
    targets: Some(2),
    act: Act::Tell,
    tone: Tone::Neutral,
    topic: Topic::Thing(6),
    intensity: 3000,
    volume: Volume::Normal,
    object: None,
};

const TURN: Turn<'static> = Turn {
    speech: SPEECH,
    cast: &[0, 71],
    seed: 0x1234_5678_abcd_ef00,
    search: Search::Indexed,
    page_size: 2,
};

const fn person(person: u32, place: u32, position: u32) -> Presence {
    Presence {
        person,
        place,
        position,
        attentive: true,
    }
}

const PEOPLE: &[Presence] = &[
    person(71, 9, 8),
    person(0, 9, 7),
    person(4, 9, 19),
    person(5, 8, 7),
];

fn scene() -> Acoustics<'static> {
    let scenario = Scenario {
        population: 4,
        crisis: false,
    };
    let routes = &[Route {
        id: 4,
        from: 8,
        to: 9,
        seconds: 10,
    }];
    Acoustics {
        map: WorldMap::import(&[9, 8], &[], routes, scenario).unwrap(),
        people: PEOPLE,
        barriers: &[Obstacle {
            place: 8,
            position: 20,
            kind: Barrier::Wall,
        }],
        noise: 0,
    }
}

#[rustfmt::skip]
const FRAME: &[u32] = &[
    23, 77, 0, 4, 2, 1, 4, 2, 2, 6, 12, 0,
    3, 1, 0, 2,
    8, 0, 0, 1, 9, 0, 1, 1, 9, 1, 2, 1, 9, 2, 3, 1,
    0, 3, 0, 0, 0,
    71, 2, 1, 0, 0,
    2,
    5, 0, 0, 0, 0,
    4, 0, 2, 1, 53,
];

fn changed(i: usize, value: u32) -> Checked<()> {
    let mut bytes = FRAME.to_vec();
    bytes[i] = value;
    decode(&bytes, scene(), TURN).map(drop)
}

#[test]
fn given_a_route_when_packing_then_only_declared_positions_and_barriers_enter_the_query() {
    let words = request(scene(), TURN).unwrap();
    assert_eq!(
        &words[..10],
        &[23, 77, 0, 2, 1, 0, 0xabcd_ef00, 0x1234_5678, 0, 2]
    );
    assert_eq!(&words[10..18], &[2, 2, 4, 1, 9, 8, 0, 71]);
    assert_eq!(&words[18..22], &[71, 9, 8, 1]);
    assert_eq!(&words[34..], &[8, 20, 6]);
}

#[test]
fn given_a_paged_projection_when_reading_then_keep_one_act_and_detached_views() {
    let view = decode(FRAME, scene(), TURN).unwrap();
    assert_eq!(format!("{view:?}"), "Audience { .. }");
    assert_eq!(view.speech(), SPEECH);
    assert_eq!((view.person(1), view.person(2)), (Some(71), None));
    assert_eq!(view.target(71), Some(true));
    assert_eq!(view.target(4), Some(false));
    assert_eq!(view.witness(0), Some(Hearing::Absent));
    assert_eq!(view.witness(5), Some(Hearing::Absent));
    assert_eq!(view.witness(1000), None);
    assert_eq!(
        view.witness(4),
        Some(Hearing::Fragment { fact: 23, tick: 77 })
    );
    assert_eq!(
        view.witness(71),
        Some(Hearing::Direct {
            fact: 23,
            tick: 77,
            tone: None
        })
    );
    assert_eq!(
        view.draw(4),
        Some(Draw {
            attempts: 1,
            word: 53
        })
    );
    assert_eq!(view.draw(71), None);
    assert_eq!(view.statistics().examined, 2);
}

#[test]
fn given_a_changed_speech_or_geometry_when_reading_then_reject_the_binding() {
    assert_eq!(changed(0, 0), Err(Reply));
    assert_eq!(changed(1, 9), Err(Reply));
    assert_eq!(changed(2, 9), Err(Reply));
    assert_eq!(changed(5, 9), Err(Reply));
    assert_eq!(changed(7, 4), Err(Reply));
    assert_eq!(changed(8, 1), Err(Reply));
    assert_eq!(changed(9, 13), Err(Reply));
    assert_eq!(changed(11, 1), Err(Reply));
}

#[test]
fn given_a_damaged_index_when_reading_then_reject_repeated_or_missing_occupants() {
    assert_eq!(changed(12, 4), Err(Reply));
    assert_eq!(changed(13, 3), Err(Reply));
    assert_eq!(changed(16, 9), Err(Reply));
    assert_eq!(changed(18, 1), Err(Reply));
    assert_eq!(changed(19, 0), Err(Reply));
    assert_eq!(changed(31, u32::MAX), Err(Reply));
}

#[test]
fn given_mixed_roles_when_reading_then_never_attach_a_view_to_a_different_slot() {
    assert_eq!(changed(32, 71), Err(Reply));
    assert_eq!(changed(34, 1), Err(Reply));
    assert_eq!(changed(38, 1), Err(Reply));
    assert_eq!(changed(43, 6), Err(Reply));
    assert_eq!(changed(44, 2), Err(Reply));
    assert_eq!(changed(48, 5), Err(Reply));
}

#[test]
fn given_a_damaged_receipt_when_reading_then_reject_unknown_channels_or_stray_words() {
    assert_eq!(changed(39, 3), Err(Reply));
    assert_eq!(changed(40, 1), Err(Reply));
    assert_eq!(changed(47, 1), Err(Reply));
    assert_eq!(changed(51, 0), Err(Reply));
    assert_eq!(changed(51, 65), Err(Reply));
    assert_eq!(changed(52, u32::MAX), Err(Reply));
}

#[test]
fn given_incomplete_or_extra_pages_when_reading_then_discard_the_entire_projection() {
    assert_eq!(changed(42, 1), Err(Reply));
    assert_eq!(decode(&FRAME[..11], scene(), TURN).map(drop), Err(Reply));
    assert_eq!(decode(&FRAME[..52], scene(), TURN).map(drop), Err(Reply));
    let mut extra = FRAME.to_vec();
    extra.push(0);
    assert_eq!(decode(&extra, scene(), TURN).map(drop), Err(Reply));
}

#[test]
fn given_an_exhaustive_scan_when_reading_then_require_the_full_number_of_pairs() {
    let turn = Turn {
        search: Search::Exhaustive,
        ..TURN
    };
    let mut words = vec![23, 77, 0, 4, 2, 1, 0, 3, 2, 12, 12, 1, 1, 2, 3, 0];
    words.extend_from_slice(&FRAME[32..43]);
    words.extend_from_slice(&FRAME[48..]);
    words.extend_from_slice(&FRAME[43..48]);
    assert_eq!(
        decode(&words, scene(), turn).unwrap().statistics().pairs,
        12
    );
    words[9] = 11;
    assert_eq!(decode(&words, scene(), turn).map(drop), Err(Reply));
}

#[test]
fn given_oversized_or_nonverbal_requests_when_submitting_then_preserve_the_source() {
    let mut snapshot = scene();
    let people = vec![PEOPLE[0]; 377];
    snapshot.people = &people;
    assert_eq!(request(snapshot, TURN), Err(Error::Shape));
    let mut turn = TURN;
    turn.speech.act = Act::StaySilent;
    assert_eq!(request(scene(), turn), Err(Error::Shape));
    assert_eq!(TURN.speech, SPEECH);
}

#[test]
fn given_an_invalid_block_when_submitting_then_fail_before_the_worker() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    assert_eq!(
        gpu.listeners(scene(), TURN, 63).map(drop),
        Err(Error::Shape.into())
    );
}

#[test]
fn given_swapped_witness_ids_when_reading_then_never_expose_a_neighbors_fragment() {
    let mut forged = FRAME.to_vec();
    forged.swap(43, 48);
    assert_eq!(decode(&forged, scene(), TURN).map(drop), Err(Reply));
}
