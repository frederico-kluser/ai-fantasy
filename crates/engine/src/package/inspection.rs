//! Read the private transcript without invoking the device or supplying
//! these bytes as a replacement for freshly simulated results.
use super::{Error, tape, wire};

/// A borrowed entry of the trusted coordinator's private device log.
/// Never send these records to the presentation client.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Transaction<'a> {
    /// History (4) or society (14). Operation numbers are local to a family.
    pub job: u32,
    /// Device rule or program.
    pub operation: u32,
    /// Complete request words, little endian.
    pub input: &'a [u8],
    /// Complete response words, little endian.
    pub output: &'a [u8],
    /// Owning accepted command, empty for the initial authorization.
    pub command: &'a str,
    /// Public response to that command, empty for the initial authorization.
    pub response: &'a str,
}

fn words<'a>(bytes: &mut &'a [u8], n: u32) -> Result<&'a [u8], Error> {
    let count = (n as usize).checked_mul(4).ok_or(Error::Format)?;
    let (row, tail) = bytes.split_at_checked(count).ok_or(Error::Format)?;
    *bytes = tail;
    Ok(row)
}

fn append<'a>(
    rows: &mut Vec<Transaction<'a>>,
    command: &'a str,
    response: &'a str,
    mut bytes: &'a [u8],
) -> Result<(), Error> {
    while !bytes.is_empty() {
        let header = words(&mut bytes, 4)?;
        let [job, operation, n, m] =
            std::array::from_fn(|i| u32::from_le_bytes(header.as_chunks().0[i]));
        if !matches!(job, 4 | 14) || n > 1517 || m > 3072 || rows.len() >= 8192 {
            return Err(Error::Format);
        }
        rows.push(Transaction {
            job,
            operation,
            input: words(&mut bytes, n)?,
            output: words(&mut bytes, m)?,
            command,
            response,
        });
    }
    Ok(())
}

fn action<'a>(rows: &mut Vec<Transaction<'a>>, bytes: &'a [u8]) -> Result<(), Error> {
    let parts = wire::split(bytes)?;
    let &[key, reply, trace] = parts.as_slice() else {
        return Err(Error::Format);
    };
    match tape::step(key)? {
        tape::Step::Game(line) => {
            let text = std::str::from_utf8(reply).map_err(|_| Error::Format)?;
            append(rows, line, text, trace)
        }
        tape::Step::Fork(id) => (reply == b"fork" && trace == id.to_le_bytes())
            .then_some(())
            .ok_or(Error::Mismatch),
    }
}

/// Inspect the ordered GPU exchanges of a trusted game checkpoint. A fork
/// changes the branch without issuing a device call. This does not load state
/// or validate the decisions. Use [super::Session::resume] for that purpose.
///
/// # Errors
/// Rejects a damaged container, mismatched formation, malformed fork or
/// incomplete ledger. The diagnostic index admits up to 8,192 calls, more
/// than the 30-day profile with all 256 commands.
pub fn transactions<'a>(image: &[u8], cut: &'a [u8]) -> Result<Vec<Transaction<'a>>, Error> {
    let parts = tape::parts(image, cut)?;
    let mut rows = Vec::new();
    append(&mut rows, "", "", parts[1])?;
    for part in &parts[2..] {
        action(&mut rows, part)?;
    }
    Ok(rows)
}
