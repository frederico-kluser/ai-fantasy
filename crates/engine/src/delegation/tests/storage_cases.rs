//! Limits at the boundary between immutable input, a replay and the next grant.
use super::*;

fn encode_map(sites: &[u32], buildings: &[Building], roads: &[Route]) -> Checked<Vec<u8>> {
    let ledger = pickup::paid();
    let clock = agenda();
    let mut o = origin(&ledger, &clock);
    o.map = WorldMap::import(sites, buildings, roads, o.map.scenario()).unwrap();
    storage::origin(o)
}

#[test]
fn given_a_large_import_when_serializing_then_check_each_table_independently() {
    let sites: Vec<_> = (0..17).collect();
    let roads: Vec<_> = (0..33)
        .map(|id| Route {
            id,
            from: 3,
            to: 11,
            seconds: 4,
        })
        .collect();
    let buildings: Vec<_> = (0..65536)
        .map(|id| Building {
            id,
            place: 11,
            capacity: 3,
        })
        .collect();
    assert!(encode_map(&sites[..16], &[], &roads[..32]).is_ok());
    assert_eq!(encode_map(&sites, &[], &[]), Err(FULL));
    assert_eq!(encode_map(&sites[..16], &[], &roads), Err(FULL));
    assert_eq!(encode_map(&sites[..16], &buildings, &[]), Err(FULL));
}

fn reseal(bytes: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out.extend(crate::journal::checksum(bytes).to_le_bytes());
    out
}

#[test]
fn given_a_partial_resealed_record_when_parsed_then_reject_the_whole_stream() {
    let bytes = storage::pack(&[1, 2], &[report(DOOR), command(5, &[])]);
    let broken = reseal(&bytes[..bytes.len() - 9]);
    assert_eq!(storage::parse(&[1, 2], &broken), Err(Reply));
    let mut prefix = bytes[..14].to_vec();
    prefix[3] = b'2';
    assert_eq!(storage::parse(&[1, 2], &reseal(&prefix)), Err(Reply));
    assert_eq!(storage::parse(&[1, 2], &reseal(&bytes[..14])), Ok(vec![]));
}

#[test]
fn given_an_internal_or_duplicate_step_when_reserving_then_never_charge_a_slot() {
    assert_eq!(storage::reserve(0, Effect::Collect), Err(Reply));
    assert_eq!(storage::reserve(0, Effect::Replay), Err(Reply));
}

#[test]
fn given_a_wide_grant_when_narrowing_then_refuse_truncation() {
    let ledger = pickup::paid();
    let clock = agenda();
    let o = origin(&ledger, &clock);
    let mut grant = local();
    grant.due = 1 << 32;
    let overflow = Err(SocietyError::Refused(Refusal::Range));
    assert_eq!(wire::opening(o, grant), overflow);
    let trip = Resolution {
        event: grant,
        granted: true,
        draw: 0,
    };
    assert_eq!(wire::grants(trip, trip), overflow);
    grant.start = grant.due;
    assert_eq!(wire::opening(o, grant), overflow);
}

#[test]
fn given_a_physical_report_when_echoed_then_check_both_halves_of_the_time() {
    let mut f = ARRIVAL;
    f.0[22] = 2;
    let blocked = WalkReply {
        key: KEY,
        outcome: WalkOutcome::Blocked { at: 17 },
    };
    assert_eq!(f.accepted(), Ok(blocked));
    let words = packet(f, &POST);
    assert_eq!(decode(A, report(blocked), &words).unwrap().frame, f);
    let late = WalkReply {
        key: KEY,
        outcome: WalkOutcome::Blocked { at: (1 << 32) + 17 },
    };
    assert_eq!(decode(A, report(late), &words), Err(Reply));
}
