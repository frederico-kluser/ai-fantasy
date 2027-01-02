//! HCJ1 little-endian commands and byte-exact GPU receipts. Treat saved
//! receipts as opaque reference bytes, never as a source of simulated state.
use super::{Clock, Command, Event, Journal, JournalError, MAX_RECORDS, Tick};
use crate::clock::LIMIT;

const MAGIC: &[u8; 8] = b"HCJ1LE\r\n";
const EVENT_BYTES: usize = 40;
const MIN_RECEIPT: usize = 24 + 3 * 4 + 16;
// Each event is either pending (at most one active ID), or resolved (flag and draw).
const MAX_RECEIPT: usize = MIN_RECEIPT + LIMIT * (EVENT_BYTES + 8);
const MAX_RECORD: usize = 8 + 4 + LIMIT * EVENT_BYTES + 4 + MAX_RECEIPT;
pub(crate) const MAX_BYTES: usize = 8 + 24 + 4 + MAX_RECORDS * MAX_RECORD + 8;

// FNV-1a checks storage integrity only. The GPU verifies simulation results.
pub(crate) const fn checksum(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    let mut i = 0;
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u64).wrapping_mul(0x100000001b3);
        i += 1;
    }
    hash
}

fn coordinates(out: &mut Vec<u8>, clock: &Clock) {
    for n in [clock.now, clock.seed, clock.cursor] {
        out.extend(n.to_le_bytes());
    }
}

fn event(out: &mut Vec<u8>, value: &Event) {
    out.extend(value.id.to_le_bytes());
    for n in [value.actor, value.phase, value.resource, value.priority] {
        out.extend(n.to_le_bytes());
    }
    out.extend(value.start.to_le_bytes());
    out.extend(value.due.to_le_bytes());
}

fn requests(out: &mut Vec<u8>, entries: &[Event]) {
    out.extend((entries.len() as u32).to_le_bytes());
    for entry in entries {
        event(out, entry);
    }
}

pub(super) fn receipt(tick: &Tick) -> Vec<u8> {
    let mut out = Vec::with_capacity(MAX_RECEIPT);
    coordinates(&mut out, &tick.clock);
    requests(&mut out, &tick.clock.events);
    out.extend((tick.resolved.len() as u32).to_le_bytes());
    for decision in &tick.resolved {
        event(&mut out, &decision.event);
        out.push(u8::from(decision.granted));
        out.extend(decision.draw.to_le_bytes());
    }
    out.extend((tick.active.len() as u32).to_le_bytes());
    for id in &tick.active {
        out.extend(id.to_le_bytes());
    }
    for n in tick.next {
        out.extend(n.to_le_bytes());
    }
    out
}

pub(super) fn encode(journal: &Journal) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    coordinates(&mut bytes, &journal.origin);
    bytes.extend((journal.revision() as u32).to_le_bytes());
    for record in journal.records() {
        bytes.extend(record.command.until.to_le_bytes());
        requests(&mut bytes, &record.command.events);
        let body = receipt(&record.tick);
        bytes.extend((body.len() as u32).to_le_bytes());
        bytes.extend(body);
    }
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

#[derive(Debug)]
pub(super) struct Saved<'a> {
    pub origin: Clock,
    pub records: Vec<(Command, &'a [u8])>,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], JournalError> {
        self.0.split_off(..n).ok_or(JournalError::Format)
    }

    fn word(&mut self) -> Result<u32, JournalError> {
        let bytes = self.take(4)?.try_into().map_err(|_| JournalError::Format)?;
        Ok(u32::from_le_bytes(bytes))
    }

    fn wide(&mut self) -> Result<u64, JournalError> {
        let bytes = self.take(8)?.try_into().map_err(|_| JournalError::Format)?;
        Ok(u64::from_le_bytes(bytes))
    }

    fn event(&mut self) -> Result<Event, JournalError> {
        Ok(Event {
            id: self.wide()?,
            actor: self.word()?,
            phase: self.word()?,
            resource: self.word()?,
            priority: self.word()?,
            start: self.wide()?,
            due: self.wide()?,
        })
    }

    fn record(&mut self) -> Result<(Command, &'a [u8]), JournalError> {
        let until = self.wide()?;
        let n = self.word()? as usize;
        if n > LIMIT {
            return Err(JournalError::Format);
        }
        let events = (0..n).map(|_| self.event()).collect::<Result<_, _>>()?;
        let size = self.word()? as usize;
        if !(MIN_RECEIPT..=MAX_RECEIPT).contains(&size) {
            return Err(JournalError::Format);
        }
        Ok((Command { until, events }, self.take(size)?))
    }
}

pub(super) fn read(input: impl std::io::Read) -> Result<Vec<u8>, JournalError> {
    use std::io::Read;
    let mut bytes = Vec::new();
    input.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err(JournalError::Format);
    }
    Ok(bytes)
}

pub(super) fn parse(bytes: &[u8]) -> Result<Saved<'_>, JournalError> {
    let (body, stamp) = bytes.split_last_chunk::<8>().ok_or(JournalError::Format)?;
    if checksum(body) != u64::from_le_bytes(*stamp) {
        return Err(JournalError::Format);
    }
    let mut reader = Reader(body.strip_prefix(MAGIC).ok_or(JournalError::Format)?);
    let origin = Clock {
        now: reader.wide()?,
        seed: reader.wide()?,
        cursor: reader.wide()?,
        events: Vec::new(),
    };
    let n = reader.word()? as usize;
    if !(1..=MAX_RECORDS).contains(&n) {
        return Err(JournalError::Format);
    }
    let records = (0..n).map(|_| reader.record()).collect::<Result<_, _>>()?;
    if !reader.0.is_empty() {
        return Err(JournalError::Format);
    }
    Ok(Saved { origin, records })
}
