//! Fixed layouts and authentic hearing fields. Derived support is never saved.
use super::*;
use crate::journal::checksum;

pub(super) fn wide(r: &[u32], i: usize) -> u64 {
    u64::from(r[i]) | (u64::from(r[i + 1]) << 32)
}

fn pair(v: u64) -> [u32; 2] {
    [v as u32, (v >> 32) as u32]
}

pub(super) fn address(r: &[u32]) -> Address {
    Address {
        observer: r[2],
        evaluated: r[3],
        proposition: wide(r, 4),
    }
}

pub(super) fn start(a: Address, creditor: u32, stable: i32) -> Vec<u32> {
    let [lo, hi] = pair(a.proposition);
    vec![
        0,
        NONE,
        a.observer,
        a.evaluated,
        lo,
        hi,
        stable as u32,
        creditor,
    ]
}

pub(super) fn own(a: Address, e: Observation, access: u32) -> [u32; ROW] {
    let [lo, hi] = pair(e.fact);
    let [incident, branch] = pair(e.occurrence.unwrap_or(u64::MAX));
    let [key, high] = pair(a.proposition);
    [
        lo,
        hi,
        e.at,
        a.observer,
        0,
        e.version as u32,
        a.observer,
        e.fidelity,
        0,
        0,
        a.observer,
        lo,
        hi,
        incident,
        branch,
        a.evaluated,
        key,
        high,
        0,
        NONE,
        NONE,
        0,
        0,
        access,
    ]
}

pub(super) fn recalled(a: Address, r: Recalled) -> [u32; ROW] {
    let e = r.episode;
    let direct = u32::from(e.direct) << 8;
    let event = Observation {
        at: e.received,
        fact: r.fact,
        occurrence: r.occurrence,
        version: r.version,
        fidelity: e.fidelity,
    };
    own(a, event, direct | e.topic as u32)
}

pub(super) fn speak(capture: &Capture, m: &Memory, style: Style) -> [u32; 29] {
    let turn = capture.turn();
    let mut w = [0; 29];
    w[0] = 1;
    w[1..19].copy_from_slice(&m.row[..18]);
    let [lo, hi] = pair(turn.id);
    let mentioned = match turn.speech.map(|s| s.topic) {
        Some(Topic::Person(slot)) => turn.person(slot),
        _ => None,
    };
    w[19..].copy_from_slice(&[
        m.trace.owner,
        m.copy.id,
        lo,
        hi,
        turn.at,
        turn.speaker.unwrap_or(NONE),
        turn.act as u32,
        mentioned.unwrap_or(NONE),
        turn.duration,
        style as u32,
    ]);
    w
}

pub(super) fn heard(
    body: &[u32; 18],
    view: Option<crate::turns::Receipt>,
    how: Reception,
) -> Result<[u32; ROW]> {
    if how.target == Some(0) {
        return Err(BAD);
    }
    let mut r = [0; ROW];
    r[..18].copy_from_slice(body);
    let channel = match view.map(|v| v.hearing) {
        Some(Hearing::Direct { .. }) => 1,
        Some(Hearing::Fragment { .. }) => 2,
        _ => 0,
    };
    let mentioned = view.and_then(|v| v.mentioned).unwrap_or(NONE);
    let speaker = view.and_then(|v| v.speaker).unwrap_or(NONE);
    r[18..].copy_from_slice(&[
        channel,
        mentioned,
        speaker,
        how.trust as u32,
        how.target.unwrap_or(0),
        0,
    ]);
    Ok(r)
}

pub(super) fn save(words: &[u32]) -> Vec<u8> {
    let mut bytes = b"HCR1".to_vec();
    bytes.extend(words.iter().flat_map(|w| w.to_le_bytes()));
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

pub(super) fn parse(bytes: &[u8]) -> Result<Vec<u32>> {
    if !(12 + HEAD * 4..=12 + (HEAD + LIMIT * ROW) * 4).contains(&bytes.len()) {
        return Err(BAD);
    }
    let (body, check) = bytes.split_last_chunk::<8>().ok_or(BAD)?;
    if checksum(body) != u64::from_le_bytes(*check) {
        return Err(BAD);
    }
    let (rows, tail) = body.strip_prefix(b"HCR1").ok_or(BAD)?.as_chunks::<4>();
    if !tail.is_empty() || !(rows.len() - HEAD).is_multiple_of(ROW) {
        return Err(BAD);
    }
    let words: Vec<_> = rows.iter().copied().map(u32::from_le_bytes).collect();
    if words[..2] != [0, NONE] {
        return Err(BAD);
    }
    for row in words[HEAD..].as_chunks::<ROW>().0 {
        if row[4] == 0 && row[19..21] != [NONE, NONE] {
            return Err(BAD);
        }
    }
    Ok(words)
}
