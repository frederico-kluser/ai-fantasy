//! Single-row worker for an already formed village. This entry has no link
//! to the general dispatch table, development probes or map creation.
#[cfg(target_os = "macos")]
use super::worker;
use super::{Error, pages, rules};
use crate::device::probe::Batch;
use hermeneutic_schema::rule::Rule;

pub(super) fn size([job, rows, width]: [u32; 3]) -> Result<usize, Error> {
    match (job, rows) {
        (4, 1) => Ok(rules::batch(1, width)?.input_bytes()),
        (pages::JOB, 1) => pages::size(1, width),
        _ => Err(Error::Input),
    }
}

pub(super) fn history(width: u32, input: &[u8]) -> Result<(Batch, rules::Library), Error> {
    let (batch, image) = rules::admit(1, width, input)?;
    let word = input.first_chunk().ok_or(Error::Input)?;
    match (Rule::decode(u32::from_le_bytes(*word)), image) {
        (Some(Rule::Timeline), rules::Library::History)
        | (Some(Rule::Production), rules::Library::Production) => Ok((batch, image)),
        _ => Err(Error::Input),
    }
}

struct Entry {
    program: pages::Program,
    #[cfg(target_os = "macos")]
    image: &'static [u8],
}

macro_rules! entry {
    ($program:ident, $name:ident) => {
        Entry {
            program: pages::Program::$program,
            #[cfg(target_os = "macos")]
            image: worker::$name,
        }
    };
}

const PROGRAMS: &[Entry] = &[
    entry!(Agenda, AGENDA),
    entry!(Biography, BIOGRAPHY),
    entry!(Recall, RECALL),
    entry!(Session, SESSION),
    entry!(Shifts, SHIFTS),
    entry!(Practice, PRACTICE),
    entry!(Households, HOUSEHOLDS),
    entry!(Repair, REPAIR),
    entry!(Bulletins, BULLETINS),
    entry!(Quality, QUALITY),
];

pub(super) fn society(width: u32, input: Vec<u8>) -> Result<(pages::Frame, usize), Error> {
    let frame = pages::Frame::admit([pages::JOB, 1, width], input)?;
    let index = PROGRAMS
        .iter()
        .position(|e| e.program == frame.program)
        .ok_or(Error::Input)?;
    Ok((frame, index))
}

#[cfg(target_os = "macos")]
fn run([job, rows, width]: [u32; 3], input: Vec<u8>) -> Result<String, Error> {
    use std::io::Write;
    if job == pages::JOB {
        let (page, index) = society(width, input)?;
        return worker::run_page(page, PROGRAMS[index].image);
    }
    let (batch, tag) = history(width, &input)?;
    let library = match tag {
        rules::Library::History => worker::HISTORY,
        rules::Library::Production => worker::PRODUCTION,
        _ => return Err(Error::Input),
    };
    let (gpu, output) = worker::run_history(batch, &input, library, rows, width)?;
    worker::permit(5)?;
    std::io::stdout()
        .lock()
        .write_all(&output)
        .map_err(|_| Error::Dispatch)?;
    Ok(gpu)
}

/// Serve exactly one supervised game operation using reviewed embedded images.
///
/// # Errors
/// Refuses other jobs, authoring libraries, invalid input or a failed GPU or
/// supervisor check. No unverified output is returned.
#[cfg(target_os = "macos")]
pub fn serve_game() -> Result<(), Error> {
    use std::io::Read;
    let mut reader = std::io::stdin().lock();
    let mut header = [[0; 4]; 3];
    reader
        .read_exact(header.as_flattened_mut())
        .map_err(|_| Error::Input)?;
    let cmd @ [job, rows, width] = header.map(u32::from_le_bytes);
    let mut input = vec![0; size(cmd)?];
    reader.read_exact(&mut input).map_err(|_| Error::Input)?;
    drop(reader);
    let gpu = run(cmd, input)?;
    eprintln!("Metal device={gpu} job={job} rows={rows} width={width}");
    Ok(())
}
