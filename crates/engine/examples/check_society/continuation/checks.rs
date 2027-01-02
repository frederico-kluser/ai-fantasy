//! Read only the issued journey, completed payment and confirmed clock receipts.
use hermeneutic_core::{game::PendingWalk, households::Custody};

pub(super) fn arrival() -> u64 {
    15 * 86_400 + 14_400
}

pub(super) struct Messages {
    pub(super) walk: String,
    pub(super) report: String,
    pub(super) event: String,
}

pub(super) fn journey(trip: PendingWalk, from: u32, blocked: bool) -> Option<Messages> {
    let (edge, seconds) = match from {
        0 => (1, 180),
        1 => (3, 40),
        2 => (5, 240),
        _ => return None,
    };
    let key = trip.key();
    // Fifteen closings, three changes of focus and the pending command.
    let expected = if blocked { (2, 20, 16) } else { (1, 19, 16) };
    if (key.branch, key.revision, key.id) != expected {
        return None;
    }
    let route = (
        trip.destination(),
        trip.expected_duration(),
        trip.expected_arrival(),
    );
    if route != (42, seconds, arrival()) {
        return None;
    }
    let id = format!("{} {} {}", key.branch, key.revision, key.id);
    let actor = trip.actor();
    let start = trip.departure();
    let due = trip.expected_arrival();
    let (answer, place) = if blocked {
        ("blocked", from)
    } else {
        ("arrived", 42)
    };
    Some(Messages {
        walk: format!("WALK {id} {actor} {from} 42 {start} {due} {edge}"),
        report: format!("REPORT {id} {answer} {due}"),
        event: format!("EVENT {id} 2 {answer} {actor} {place} {due}"),
    })
}

pub(super) fn reclaimed(
    claim: Custody,
    opening: Option<Custody>,
    payment: u32,
    delivered: bool,
    closing: Option<Custody>,
) -> bool {
    opening == Some(claim) && payment == 0 && delivered && closing.is_none()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Preview {
    pub(super) seed: u64,
    pub(super) cursor: u64,
    pub(super) next: [u32; 4],
}

fn pair(words: &[u32]) -> u64 {
    u64::from(words[0]) | (u64::from(words[1]) << 32)
}

pub(super) fn grant(input: &[u8], output: &[u8], previous: Option<Preview>) -> Option<Preview> {
    // One granted shift in each scheduled hour. Read the recorded draw,
    // never generate an alternative on the host.
    let (header, payload) = input.split_first_chunk::<8>()?;
    if *header != [14, 0, 0, 0, 19, 0, 0, 0] {
        return None;
    }
    let x: &[u8; 76] = payload.try_into().ok()?;
    let y: &[u8; 84] = output.try_into().ok()?;
    let x: [u32; 19] = std::array::from_fn(|i| u32::from_le_bytes(x.as_chunks::<4>().0[i]));
    let y: [u32; 21] = std::array::from_fn(|i| u32::from_le_bytes(y.as_chunks::<4>().0[i]));
    if x[2..4] != y[..2] || x[8..] != y[8..19] || x[8] != 1 || y[19] != 2 {
        return None;
    }
    let seed = pair(&x[4..]);
    let cursor = pair(&x[6..]);
    if pair(&y[2..]) != cursor.checked_add(1)? {
        return None;
    }
    if previous.is_some_and(|p| (p.seed, p.cursor, p.next[0]) != (seed, cursor, y[20])) {
        return None;
    }
    Some(Preview {
        seed,
        cursor: pair(&y[2..]),
        next: y[4..8].try_into().ok()?,
    })
}
