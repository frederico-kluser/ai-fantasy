//! Offline audit of host-supplied ownership marks. Addresses are synthetic
//! integers used only for checked arena lookups and are never dereferenced.

use hermeneutic_memory::{
    Limits, Span,
    arena::{Access, Arena, Class, Error, Handle, Slice},
    probe::{INDEX, NEXT, PUBLISHED, QUEUE, ROOT, SCRATCH, plan},
};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

const BASE: u64 = 0x1_0000_0000;
const EDGE: usize = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Pass {
    Index,
    Step,
    Read,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Fault {
    Capacity,
    Geometry,
    Disabled,
    ReadOnly,
    Range,
    Foreign,
    Missing(u32),
    Duplicate(u32),
    Concurrent(u32),
    Guard(usize),
}

#[derive(Clone, Copy)]
pub(super) struct Write {
    pub pass: Pass,
    pub at: u64,
    pub bytes: u64,
    pub owner: u64,
}

// The two guards live outside the mirror's payload even when the original
// layout has no padding. The audit retains the exclusive claim separately.
pub(super) struct Column {
    _claim: Slice,
    pub key: Handle,
    pub span: Span,
    pub image: Vec<u8>,
    edges: [[u8; EDGE]; 2],
    unit: u64,
    marks: Vec<AtomicU64>,
}

impl Column {
    fn new(slot: usize, claim: Slice, span: Span, unit: u64, writable: bool) -> Self {
        let handle = claim.handle();
        let field = handle.slot() as u8;
        let edge = |side| [b'H', b'C', b'V', b'M', slot as u8, field, side, 0xa5];
        let edges = [edge(0), edge(1)];
        let end = EDGE + span.bytes as usize;
        let mut image = vec![0xd3; end + EDGE];
        image[..EDGE].copy_from_slice(&edges[0]);
        image[end..].copy_from_slice(&edges[1]);
        let rows = if writable { span.bytes / unit } else { 0 };
        Self {
            _claim: claim,
            key: if writable {
                handle.write_only()
            } else {
                handle.read_only()
            },
            span,
            image,
            edges,
            unit,
            marks: (0..rows).map(|_| AtomicU64::new(0)).collect(),
        }
    }

    pub fn check_guards(&self) -> Result<(), Fault> {
        let end = EDGE + self.span.bytes as usize;
        if self.image.len() != end + EDGE {
            return Err(Fault::Range);
        }
        for (at, edge) in [0, end].into_iter().zip(&self.edges) {
            let actual = &self.image[at..at + EDGE];
            if let Some(i) = actual.iter().zip(edge).position(|(a, b)| a != b) {
                return Err(Fault::Guard(at + i));
            }
        }
        Ok(())
    }

    fn claim(&self, row: u32, owner: u64) -> Result<(), Fault> {
        let mark = self.marks.get(row as usize).ok_or(Fault::Range)?;
        match mark.compare_exchange(0, owner, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => Ok(()),
            Err(existing) if existing == owner => Err(Fault::Duplicate(row)),
            Err(_) => Err(Fault::Concurrent(row)),
        }
    }

    fn verify(&self, width: u32) -> Result<(), Fault> {
        self.check_guards()?;
        for (row, mark) in self.marks.iter().enumerate() {
            let owner = mark.load(Ordering::Relaxed);
            if owner == 0 {
                return Err(Fault::Missing(row as u32));
            }
            let lane = owner & 0xffff;
            let block = (owner >> 16) & 0xffff_ffff;
            let width = u64::from(width);
            if owner >> 48 != width || lane >= width || block * width + lane != row as u64 {
                return Err(Fault::Foreign);
            }
        }
        Ok(())
    }
}

pub(super) struct Map {
    arena: Arena<3>,
    violation: OnceLock<Fault>,
    pub columns: Vec<Column>,
    pass: Option<Pass>,
    width: u32,
}

fn writer(slot: usize) -> Result<Option<Pass>, Fault> {
    match slot {
        ROOT | PUBLISHED => Ok(None),
        INDEX => Ok(Some(Pass::Index)),
        SCRATCH | NEXT => Ok(Some(Pass::Step)),
        QUEUE => Ok(Some(Pass::Read)),
        _ => Err(Fault::Disabled),
    }
}

impl Map {
    pub fn new(slot: usize, rows: u32, width: u32, reader: bool) -> Result<Self, Fault> {
        if rows == 0 || !matches!(width, 64 | 128 | 256) {
            return Err(Fault::Geometry);
        }
        let pass = writer(slot)?;
        let price = plan(reader)
            .price(rows.into())
            .map_err(|_| Fault::Capacity)?;
        if price.peak().device > Limits::PROBE.buffers {
            return Err(Fault::Capacity);
        }
        let line = &price.lines[slot];
        if line.buffer.copies == 0 {
            return Err(Fault::Disabled);
        }
        let mut arena = Arena::new(Class::Temporary, line.layout.bytes);
        arena.bind(BASE).map_err(|_| Fault::Range)?;
        let mut columns = Vec::new();
        for (&span, field) in line.layout.spans.iter().zip(line.buffer.columns) {
            let claim = arena
                .reserve(span.bytes, field.align)
                .map_err(|_| Fault::Range)?;
            if claim.offset() != span.offset || claim.bytes() != span.bytes {
                return Err(Fault::Range);
            }
            columns.push(Column::new(slot, claim, span, field.width, pass.is_some()));
        }
        if arena.usage().free != line.layout.tail {
            return Err(Fault::Range);
        }
        Ok(Self {
            arena,
            columns,
            pass,
            width,
            violation: OnceLock::new(),
        })
    }

    fn resolve(&self, column: &Column, key: &Handle, write: Write) -> Result<u32, Fault> {
        if key.slot() != column.key.slot() {
            return Err(Fault::Foreign);
        }
        let offset = write
            .at
            .checked_sub(column.span.offset)
            .ok_or(Fault::Range)?;
        if write.bytes != column.unit || !offset.is_multiple_of(column.unit) {
            return Err(Fault::Range);
        }
        self.arena
            .address(key, Access::Write, (offset, write.bytes), BASE)
            .map_err(|error| match error {
                Error::Foreign => Fault::Foreign,
                Error::Permission => Fault::ReadOnly,
                _ => Fault::Range,
            })?;
        if self.pass != Some(write.pass) || write.owner == 0 {
            return Err(Fault::Foreign);
        }
        u32::try_from(offset / column.unit).map_err(|_| Fault::Range)
    }

    fn claim(&self, field: usize, key: &Handle, write: Write) -> Result<(), Fault> {
        let col = self.columns.get(field).ok_or(Fault::Range)?;
        let row = self.resolve(col, key, write)?;
        col.claim(row, write.owner)
    }

    pub fn record(&self, field: usize, key: &Handle, write: Write) -> Result<(), Fault> {
        // A lost race leaves the original stamp intact. The final verdict must
        // retain the failure even when that first owner was the correct one.
        self.claim(field, key, write).inspect_err(|&error| {
            let _ = self.violation.set(error);
        })
    }

    pub fn verify(&self) -> Result<(), Fault> {
        if let Some(&error) = self.violation.get() {
            return Err(error);
        }
        for col in &self.columns {
            col.verify(self.width)?;
        }
        Ok(())
    }
}
