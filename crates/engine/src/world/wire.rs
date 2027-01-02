//! HCU1. Ordered, nonempty frames with a bounded length and no ignored suffix.
use super::*;
use crate::journal::checksum;

const MAGIC: &[u8; 8] = b"HCU1LE\r\n";
pub(super) const FIELDS: usize = 10;
const MAX_RECORDS: usize = 4096;
const MAX_COMMANDS: usize = 16;

// This profile uses the reviewed source, compiler and library identities
// frozen by the Metal bridge. The producer also binds its own recipe ID.
const RULES: u64 = checksum(
    concat!(
        include_str!("../../../../kernels/metal/build.py"),
        "\0",
        include_str!("../../../../kernels/metal/society_bridge.py"),
        "\0",
        include_str!("../../../../kernels/metal/history_bridge.py"),
        "\0",
        include_str!("../../../../kernels/metal/bridge.py")
    )
    .as_bytes(),
);

pub(super) fn append(bytes: &mut Vec<u8>, part: &[u8]) -> Result<()> {
    let size = bytes.len().checked_add(part.len()).ok_or(Error::Format)?;
    if size > LIMIT {
        return Err(Error::Format);
    }
    bytes.extend(part);
    Ok(())
}

pub(crate) fn records(parts: &[impl AsRef<[u8]>]) -> Result<Vec<u8>> {
    if parts.is_empty() || parts.len() > MAX_RECORDS {
        return Err(Error::Format);
    }
    let mut bytes = vec![];
    for (index, part) in parts.iter().enumerate() {
        let part = part.as_ref();
        if part.is_empty() {
            return Err(Error::Format);
        }
        let size = u32::try_from(part.len()).map_err(|_| Error::Format)?;
        append(&mut bytes, &((index + 1) as u32).to_le_bytes())?;
        append(&mut bytes, &size.to_le_bytes())?;
        append(&mut bytes, part)?;
    }
    Ok(bytes)
}

pub(crate) fn split(mut bytes: &[u8]) -> Result<Vec<&[u8]>> {
    if bytes.len() > LIMIT || bytes.is_empty() {
        return Err(Error::Format);
    }
    let mut parts = Vec::new();
    while !bytes.is_empty() {
        let (tag, next) = bytes.split_first_chunk::<4>().ok_or(Error::Format)?;
        let (size, next) = next.split_first_chunk::<4>().ok_or(Error::Format)?;
        if parts.len() == MAX_RECORDS || u32::from_le_bytes(*tag) as usize != parts.len() + 1 {
            return Err(Error::Format);
        }
        let (part, tail) = next
            .split_at_checked(u32::from_le_bytes(*size) as usize)
            .ok_or(Error::Format)?;
        if part.is_empty() {
            return Err(Error::Format);
        }
        parts.push(part);
        bytes = tail;
    }
    Ok(parts)
}

pub(super) fn pack(profile: u64, parts: &[impl AsRef<[u8]>]) -> Result<Vec<u8>> {
    if parts.len() != FIELDS {
        return Err(Error::Format);
    }
    envelope(profile, parts)
}

// Other internal profiles share the framing, integrity and publication rules.
// They validate their own field counts before decoding application records.
pub(crate) fn envelope(profile: u64, parts: &[impl AsRef<[u8]>]) -> Result<Vec<u8>> {
    if profile == 0 {
        return Err(Error::Format);
    }
    let mut bytes = MAGIC.to_vec();
    bytes.extend(profile.to_le_bytes());
    bytes.extend(RULES.to_le_bytes());
    append(&mut bytes, &records(parts)?)?;
    let sum = checksum(&bytes);
    append(&mut bytes, &sum.to_le_bytes())?;
    Ok(bytes)
}

pub(crate) fn sections(profile: u64, bytes: &[u8]) -> Result<Vec<&[u8]>> {
    if bytes.len() > LIMIT || !bytes.starts_with(MAGIC) {
        return Err(Error::Format);
    }
    let (body, sum) = bytes.split_last_chunk::<8>().ok_or(Error::Format)?;
    if checksum(body) != u64::from_le_bytes(*sum) || body.len() < 24 {
        return Err(Error::Format);
    }
    if profile == 0 || body[8..16] != profile.to_le_bytes() || body[16..24] != RULES.to_le_bytes() {
        return Err(Error::Rules);
    }
    split(&body[24..])
}

pub(super) fn decode(profile: u64, bytes: &[u8]) -> Result<Vec<&[u8]>> {
    let parts = sections(profile, bytes)?;
    if parts.len() != FIELDS {
        return Err(Error::Format);
    }
    Ok(parts)
}

fn encode(cmd: Step) -> [u64; 5] {
    match cmd {
        Step::Fork(branch) => [1, branch.into(), 0, 0, 0],
        Step::Answer(WalkReply { key, outcome }) => {
            let (tag, at) = match outcome {
                WalkOutcome::Arrived { at } => (2, at),
                WalkOutcome::DoorLocked { at } => (3, at),
                WalkOutcome::Blocked { at } => (4, at),
            };
            [tag, key.branch, key.revision, key.id, at]
        }
        Step::Finish => [5, 0, 0, 0, 0],
    }
}

pub(super) fn commands(steps: &[Step]) -> Vec<u8> {
    let mut bytes = vec![steps.len() as u8];
    for &cmd in steps {
        bytes.extend(encode(cmd).into_iter().flat_map(u64::to_le_bytes));
    }
    bytes
}

fn command(row: &[u8; 40]) -> Result<Step> {
    let [tag, branch, revision, id, at] = std::array::from_fn(|i| {
        let mut word = [0; 8];
        word.copy_from_slice(&row[i * 8..i * 8 + 8]);
        u64::from_le_bytes(word)
    });
    let key = ActionKey {
        branch,
        revision,
        id,
    };
    let outcome = match tag {
        1 if [revision, id, at] == [0; 3] => {
            return Ok(Step::Fork(
                u32::try_from(branch).map_err(|_| Error::Format)?,
            ));
        }
        2 => WalkOutcome::Arrived { at },
        3 => WalkOutcome::DoorLocked { at },
        4 => WalkOutcome::Blocked { at },
        5 if [branch, revision, id, at] == [0; 4] => return Ok(Step::Finish),
        _ => return Err(Error::Format),
    };
    if at == 0 {
        return Err(Error::Format);
    }
    Ok(Step::Answer(WalkReply { key, outcome }))
}

pub(super) fn steps(bytes: &[u8]) -> Result<Vec<Step>> {
    let (&count, body) = bytes.split_first().ok_or(Error::Format)?;
    if count as usize > MAX_COMMANDS || body.len() != count as usize * 40 {
        return Err(Error::Format);
    }
    body.as_chunks::<40>().0.iter().map(command).collect()
}

pub(super) fn capacity(steps: &[Step]) -> Result<()> {
    // Reserve room for the reply and the follow-up even after branching.
    if steps.len() + 2 >= MAX_COMMANDS {
        return Err(Error::Format);
    }
    Ok(())
}

#[cfg(unix)]
pub(crate) fn publish(path: &std::path::Path, blob: &[u8]) -> Result<()> {
    use std::io::Write;
    crate::checkpoint::persist(path, |file| Ok(file.write_all(blob)?))
}
