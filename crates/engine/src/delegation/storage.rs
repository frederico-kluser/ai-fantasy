//! Private command stream. HCD1 is a replay aid, not an authentication protocol.
use super::*;
use crate::journal::checksum;
use wire::split;

fn geography(w: &mut Vec<u32>, map: WorldMap<'_>) -> Checked<()> {
    let s = map.scenario();
    let (sites, buildings, roads) = (map.places(), map.buildings(), map.routes());
    if sites.len() > 16 || roads.len() > 32 || buildings.len() > u16::MAX as usize {
        return Err(FULL);
    }
    w.extend([
        s.population,
        s.crisis.into(),
        sites.len() as u32,
        buildings.len() as u32,
        roads.len() as u32,
    ]);
    w.extend(sites);
    for b in buildings {
        w.extend([b.id, b.place, b.capacity]);
    }
    for r in roads {
        w.extend([r.id, r.from, r.to]);
        w.extend(split(r.seconds));
    }
    Ok(())
}

pub(super) fn origin(o: Origin<'_>) -> Checked<Vec<u8>> {
    if o.clock.events.len() > 62 || o.ledger.receipts().len() > 62 {
        return Err(FULL);
    }
    let mut words = vec![o.order, o.operation, o.objective, o.from, o.control as u32];
    for key in [o.key.branch, o.key.revision, o.key.id] {
        words.extend(split(key));
    }
    match o.pass {
        None => words.push(0),
        Some(p) => words.extend([1, p.id, p.actor, p.offer, p.until]),
    }
    geography(&mut words, o.map)?;
    words.extend(o.clock.words(o.clock.now));
    let mut bytes: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    bytes.extend(o.ledger.save());
    Ok(bytes)
}

pub(super) fn pack(origin: &[u8], commands: &[Command]) -> Vec<u8> {
    let mut bytes = b"HCD1".to_vec();
    bytes.extend((origin.len() as u64).to_le_bytes());
    bytes.extend(origin);
    bytes.extend(commands.iter().flatten().flat_map(|w| w.to_le_bytes()));
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

fn record(row: &[u8; 40]) -> Checked<Command> {
    let words: Command = std::array::from_fn(|i| {
        let k = i * 4;
        u32::from_le_bytes([row[k], row[k + 1], row[k + 2], row[k + 3]])
    });
    let size = match words[0] {
        1 => match words[2] {
            0 | 1 => 3,
            2 => 4,
            3 => 5,
            _ => return Err(Reply),
        },
        2 => 10,
        3 => 5,
        4 => 3,
        5 => 1,
        _ => return Err(Reply),
    };
    if words[size..].iter().any(|&w| w != 0) {
        return Err(Reply);
    }
    Ok(words)
}

pub(super) fn parse(origin: &[u8], bytes: &[u8]) -> Checked<Vec<Command>> {
    if bytes.len() > origin.len() + 20 + 40 * LIMIT {
        return Err(Reply);
    }
    let (body, tag) = bytes.split_last_chunk::<8>().ok_or(Reply)?;
    if checksum(body) != u64::from_le_bytes(*tag) {
        return Err(Reply);
    }
    let payload = body
        .strip_prefix(b"HCD1")
        .and_then(|w| w.strip_prefix(&(origin.len() as u64).to_le_bytes()))
        .and_then(|w| w.strip_prefix(origin))
        .ok_or(Reply)?;
    let (rows, tail) = payload.as_chunks::<40>();
    if !tail.is_empty() {
        return Err(Reply);
    }
    rows.iter().map(record).collect()
}

// Leave enough space for both the physical report and the next posting.
pub(super) fn reserve(used: usize, effect: wire::Effect) -> Checked<()> {
    use wire::Effect;
    let spare = match effect {
        Effect::Still | Effect::Cut => 2,
        Effect::Walk => 1,
        Effect::Retry | Effect::Eat => 0,
        Effect::Collect | Effect::Replay => return Err(Reply),
    };
    if used >= LIMIT - spare {
        return Err(FULL);
    }
    Ok(())
}
