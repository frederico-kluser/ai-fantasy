//! Bounded private transport for the day-fifteen checkpoint.
use hermeneutic_core::game::{ActionKey, PendingWalk, WalkOutcome, WalkReply};
use std::io::Read;

pub(super) const LIMIT: usize = 4 * 1024 * 1024;

pub(super) struct Cut<'a> {
    pub census: &'a [u8],
    pub prefix: &'a [u8],
    pub prices: &'a [u8],
    pub session: &'a [u8],
}

pub(super) fn read(input: impl Read) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    input.take(LIMIT as u64 + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() <= LIMIT).then_some(bytes)
}

pub(super) fn append(mut bytes: Vec<u8>, parts: [&[u8]; 2]) -> Option<Vec<u8>> {
    let total = parts.iter().try_fold(bytes.len(), |n, part| {
        n.checked_add(4)?.checked_add(part.len())
    })?;
    if total > LIMIT {
        return None;
    }
    bytes.reserve_exact(total - bytes.len());
    for part in parts {
        let n = u32::try_from(part.len()).ok()?;
        bytes.extend(n.to_le_bytes());
        bytes.extend(part);
    }
    Some(bytes)
}

pub(super) fn pack(prefix: Vec<u8>, prices: &[u8], session: &[u8]) -> Option<Vec<u8>> {
    let bytes = append(prefix, [prices, session])?;
    Cut::decode(&bytes)?;
    Some(bytes)
}

fn take<'a>(input: &mut &'a [u8], magic: &[u8]) -> Option<&'a [u8]> {
    let (size, rest) = input.split_first_chunk::<4>()?;
    let (value, tail) = rest.split_at_checked(u32::from_le_bytes(*size) as usize)?;
    *input = tail;
    (value.len() > magic.len() && value.starts_with(magic)).then_some(value)
}

impl<'a> Cut<'a> {
    pub(super) fn decode(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() > LIMIT {
            return None;
        }
        let mut rest = bytes;
        let census = take(&mut rest, b"HCX1")?;
        // The three social transcripts are opaque until GPU replay.
        for _ in 0..3 {
            take(&mut rest, b"")?;
        }
        let prefix = &bytes[..bytes.len() - rest.len()];
        let prices = take(&mut rest, b"HCE1LE\r\n")?;
        let session = take(&mut rest, b"HCD1")?;
        rest.is_empty().then_some(Self {
            census,
            prefix,
            prices,
            session,
        })
    }
}

// The only admissible difference in the two requests is their branch.
pub(super) fn arrivals(a: PendingWalk, b: PendingWalk) -> Option<[WalkReply; 2]> {
    let branch = b.key().branch;
    let key = ActionKey { branch, ..a.key() };
    let expected = PendingWalk::new(
        key,
        a.actor(),
        a.destination(),
        a.departure(),
        a.expected_duration(),
    )
    .ok()?;
    if a.key().branch == branch || b != expected {
        return None;
    }
    let outcome = WalkOutcome::Arrived {
        at: a.expected_arrival(),
    };
    Some([a, b].map(|walk| WalkReply {
        key: walk.key(),
        outcome,
    }))
}
