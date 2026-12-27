//! Text of a price and of a refusal. One `key=value` line for each buffer,
//! field and phase, so two receipts can be compared line by line.

use crate::{Cost, Line, Price, Refusal};
use std::fmt::{Display, Formatter, Result};

impl Display for Cost {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let Self {
            device,
            pinned,
            pageable,
        } = self;
        write!(f, "device={device} pinned={pinned} pageable={pageable}")
    }
}

/// Buffers without copies take no memory in any phase and are left out.
impl Display for Price {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for line in self.lines.iter().filter(|line| line.buffer.copies != 0) {
            describe(line, self.names, f)?;
        }
        for (name, cost) in self.names.iter().zip(&self.phases) {
            writeln!(f, "phase={name} {cost}")?;
        }
        writeln!(f, "peak {}", self.peak())
    }
}

fn describe(line: &Line, names: &[&str], f: &mut Formatter<'_>) -> Result {
    let buffer = line.buffer;
    let phase = |at: usize| names.get(at).copied().unwrap_or_default();
    writeln!(
        f,
        "buffer={} purpose={:?} place={:?} from={} to={} copies={} bytes={} slack={}",
        buffer.name,
        buffer.purpose,
        buffer.place,
        phase(buffer.life.first),
        phase(buffer.life.last),
        buffer.copies,
        line.layout.bytes,
        line.slack
    )?;
    for span in &line.layout.spans {
        writeln!(
            f,
            "field={}.{} offset={} padding={} bytes={}",
            buffer.name, span.field, span.offset, span.padding, span.bytes
        )?;
    }
    Ok(())
}

/// Sentence for the person who made the request, in the language of the CLI.
impl Display for Refusal {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f,
            "a fase {} pede {} bytes e o teto {:?} aceita {}, faltam {}",
            self.phase,
            self.needed,
            self.limit,
            self.room,
            self.missing()
        )
    }
}
