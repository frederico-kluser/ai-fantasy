//! Private single-command process. Only closed entries and host-checked shapes.
use super::{Error, counter::Frame, memory, pages, request, rules, runtime, village};
use crate::device::probe::{Batch, Vector};
use std::io::{Read, Write};

const DISPATCH: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/dispatch.metallib"));
const MEMORY: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/memory.metallib"));
const DRAWS: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/draws.metallib"));
pub(super) const HISTORY: &[u8] =
    include_bytes!(concat!(env!("HC_METAL_DIR"), "/history.metallib"));
const GEOGRAPHY: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/geography.metallib"));
const RESIDENT: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/resident.metallib"));
const PLANNING: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/planning.metallib"));
pub(super) const PRODUCTION: &[u8] =
    include_bytes!(concat!(env!("HC_METAL_DIR"), "/production.metallib"));
const ENCOUNTER: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/encounter.metallib"));
const TRADE: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/trade.metallib"));
const VILLAGE: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/village.metallib"));
pub(super) const AGENDA: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/agenda.metallib"));
pub(super) const QUALITY: &[u8] =
    include_bytes!(concat!(env!("HC_METAL_DIR"), "/quality.metallib"));
pub(super) const BULLETINS: &[u8] =
    include_bytes!(concat!(env!("HC_METAL_DIR"), "/bulletins.metallib"));
pub(super) const REPAIR: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/repair.metallib"));
pub(super) const HOUSEHOLDS: &[u8] =
    include_bytes!(concat!(env!("HC_METAL_DIR"), "/households.metallib"));
pub(super) const PRACTICE: &[u8] =
    include_bytes!(concat!(env!("HC_METAL_DIR"), "/practice.metallib"));
pub(super) const SHIFTS: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/shifts.metallib"));
pub(super) const SESSION: &[u8] =
    include_bytes!(concat!(env!("HC_METAL_DIR"), "/session.metallib"));
const PARAMETERS: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/parameters.metallib"));
const SERVICES: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/services.metallib"));
const AUTHORED: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/authored.metallib"));
const FUTURES: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/futures.metallib"));
const STORIES: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/stories.metallib"));
const DELEGATION: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/delegation.metallib"));
const RUMORS: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/rumors.metallib"));
const PRICES: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/prices.metallib"));
const LOANS: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/loans.metallib"));
const STAGING: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/staging.metallib"));
const PICKUP: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/pickup.metallib"));
const TURNS: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/turns.metallib"));
const GOALS: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/goals.metallib"));
const APPRAISAL: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/appraisal.metallib"));
pub(super) const RECALL: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/recall.metallib"));
const ROUTINES: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/routines.metallib"));
const LISTENERS: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/listeners.metallib"));
pub(super) const BIOGRAPHY: &[u8] =
    include_bytes!(concat!(env!("HC_METAL_DIR"), "/biography.metallib"));
const ADVANCE: &[u8] = include_bytes!(concat!(env!("HC_METAL_DIR"), "/advance.metallib"));

fn dispatch(rows: u32, width: u32) -> Result<String, Error> {
    let vector = Vector::new(rows, width).map_err(|_| Error::Input)?;
    let mut bytes = vector.input();
    let gpu = runtime::run(DISPATCH, c"hc_dispatch_v1", &mut bytes, rows, width)?;
    vector.verify(&bytes).map_err(|_| Error::Verification)?;
    Ok(gpu)
}

fn step(width: u32) -> Result<String, Error> {
    let mut bytes = vec![0; memory::BYTES];
    let gpu = runtime::run(MEMORY, c"hc_memory_v1", &mut bytes, memory::ROWS, width)?;
    memory::verify(&bytes[memory::ROOT..], width)?;
    Ok(gpu)
}

fn draws(input: &[u8], width: u32) -> Result<(String, Vec<u8>), Error> {
    let rows: Vec<_> = input
        .as_chunks::<24>()
        .0
        .iter()
        .map(|bytes| {
            let words = bytes.as_chunks::<4>().0;
            std::array::from_fn(|i| u32::from_le_bytes(words[i]))
        })
        .collect();
    let mut bytes = Frame::new(&rows, width)?.bytes;
    let gpu = runtime::run(DRAWS, c"hc_draws_v1", &mut bytes, rows.len() as u32, width)?;
    Ok((gpu, bytes))
}

fn history(input: &[u8], rows: u32, width: u32) -> Result<(String, Vec<u8>), Error> {
    let (batch, image) = rules::admit(rows, width, input)?;
    let library = match image {
        rules::Library::History => HISTORY,
        rules::Library::Geography => GEOGRAPHY,
        rules::Library::Resident => RESIDENT,
        rules::Library::Planning => PLANNING,
        rules::Library::Production => PRODUCTION,
        rules::Library::Encounter => ENCOUNTER,
        rules::Library::Trade => TRADE,
    };
    run_history(batch, input, library, rows, width)
}

pub(super) fn run_history(
    batch: Batch,
    input: &[u8],
    library: &[u8],
    rows: u32,
    width: u32,
) -> Result<(String, Vec<u8>), Error> {
    let mut frame = batch.frame(input).map_err(|_| Error::Input)?;
    let gpu = runtime::run(library, batch.mode().entry(), &mut frame, rows, width)?;
    Ok((gpu, rules::verify(batch, frame, input)?))
}

fn villages(cmd @ [job, rows, width]: [u32; 3], input: &[u8]) -> Result<(), Error> {
    let batch = village::batch(cmd)?;
    let library = match job {
        village::FOUND => VILLAGE,
        village::ADVANCE => ADVANCE,
        _ => return Err(Error::Input),
    };
    let mut frame = batch.frame(input).map_err(|_| Error::Input)?;
    let gpu = runtime::run(library, batch.mode().entry(), &mut frame, rows, width)?;
    permit(village::READBACK)?;
    village::send(std::io::stdout().lock(), batch, &frame, input)?;
    permit(5)?;
    eprintln!("Metal device={gpu} job={job} rows={rows} width={width}");
    Ok(())
}

fn society(cmd @ [job, rows, width]: [u32; 3], input: Vec<u8>) -> Result<(), Error> {
    let request = pages::Frame::admit(cmd, input)?;
    let library = match request.program {
        pages::Program::Agenda => AGENDA,
        pages::Program::Quality => QUALITY,
        pages::Program::Bulletins => BULLETINS,
        pages::Program::Repair => REPAIR,
        pages::Program::Households => HOUSEHOLDS,
        pages::Program::Practice => PRACTICE,
        pages::Program::Shifts => SHIFTS,
        pages::Program::Session => SESSION,
        pages::Program::Parameters => PARAMETERS,
        pages::Program::Services => SERVICES,
        pages::Program::Authored => AUTHORED,
        pages::Program::Futures => FUTURES,
        pages::Program::Stories => STORIES,
        pages::Program::Delegation => DELEGATION,
        pages::Program::Rumors => RUMORS,
        pages::Program::Prices => PRICES,
        pages::Program::Loans => LOANS,
        pages::Program::Staging => STAGING,
        pages::Program::Pickup => PICKUP,
        pages::Program::Turns => TURNS,
        pages::Program::Goals => GOALS,
        pages::Program::Appraisal => APPRAISAL,
        pages::Program::Recall => RECALL,
        pages::Program::Routines => ROUTINES,
        pages::Program::Listeners => LISTENERS,
        pages::Program::Biography => BIOGRAPHY,
    };
    let gpu = run_page(request, library)?;
    eprintln!("Metal device={gpu} job={job} rows={rows} width={width}");
    Ok(())
}

pub(super) fn run_page(request: pages::Frame, library: &[u8]) -> Result<String, Error> {
    let [_, rows, width] = request.command;
    let mut frame = request.bytes.clone();
    let gpu = runtime::run(library, c"hc_society_v1", &mut frame, rows, width)?;
    request.verify(&frame)?;
    publish_society(&frame)?;
    Ok(gpu)
}

fn publish_society(frame: &[u8]) -> Result<(), Error> {
    permit(pages::READBACK)?;
    let mut pipe = std::io::stdout().lock();
    pipe.write_all(frame)
        .and_then(|()| pipe.flush())
        .map_err(|_| Error::Dispatch)?;
    drop(pipe);
    permit(5)
}

/// Serve exactly one bounded command from the Metal supervisor.
///
/// # Errors
/// Rejects protocol and dispatch failures. A damaged village transfer
/// and an explicit refusal have distinct tags. Neither returns any rows.
pub fn serve() -> Result<(), Error> {
    let mut reader = std::io::stdin().lock();
    let mut header = [[0; 4]; 3];
    reader
        .read_exact(header.as_flattened_mut())
        .map_err(|_| Error::Input)?;
    let cmd @ [job, rows, width] = header.map(u32::from_le_bytes);
    let mut input = vec![0; request(cmd)?];
    reader.read_exact(&mut input).map_err(|_| Error::Input)?;
    drop(reader);
    let (gpu, output) = match job {
        1 => (dispatch(rows, width)?, vec![]),
        2 => (step(width)?, vec![]),
        3 => draws(&input, width)?,
        4 => history(&input, rows, width)?,
        5 | 7 => match runtime::publication::run(MEMORY, width, job == 7) {
            Ok(name) => (name, vec![]),
            Err(Error::Stopped) => return notify(STOPPED),
            Err(error) => return Err(error),
        },
        6 => runtime::capacity::run(MEMORY, rows, width)?,
        8 | 9 => (
            runtime::pricing::run(MEMORY, rows, width, job == 9)?,
            vec![],
        ),
        10 => (runtime::arenas::run(MEMORY, width)?, vec![]),
        pages::JOB => return society(cmd, input),
        village::FOUND | village::ADVANCE => return villages(cmd, &input),
        _ => return Err(Error::Input),
    };
    permit(5)?;
    let dimension = if job == 6 { "case" } else { "rows" };
    eprintln!("Metal device={gpu} job={job} {dimension}={rows} width={width}");
    std::io::stdout()
        .lock()
        .write_all(&output)
        .map_err(|_| Error::Dispatch)
}

fn notify(stage: u32) -> Result<(), Error> {
    let request = [stage, std::process::id()].map(u32::to_le_bytes);
    let mut pipe = std::io::stdout().lock();
    pipe.write_all(request.as_flattened())
        .and_then(|()| pipe.flush())
        .map_err(|_| Error::Dispatch)
}

pub(super) fn validate(stage: u32, permit: [u32; 2], parent: u32) -> Result<(), Error> {
    if (20..84).contains(&stage) && parent > 1 && permit == [0, parent] {
        return Err(Error::Stopped);
    }
    if parent <= 1 || permit != [stage, parent] {
        return Err(Error::Dispatch);
    }
    Ok(())
}

pub(super) fn permit(stage: u32) -> Result<(), Error> {
    notify(stage)?;
    let mut pair = [[0; 4]; 2];
    let mut pipe = std::io::stdin().lock();
    pipe.read_exact(pair.as_flattened_mut())
        .map_err(|_| Error::Dispatch)?;
    validate(
        stage,
        pair.map(u32::from_le_bytes),
        runtime::monitor::parent()?,
    )?;
    if stage == 5 && pipe.read(&mut [0]).map_err(|_| Error::Input)? != 0 {
        return Err(Error::Input);
    }
    Ok(())
}

pub(super) const STOPPED: u32 = 100;
pub(super) const HELD: u32 = 101;

// This adapter holds only the IPC acknowledgment. The Metal command has
// completed and passed its local checks. Never block the GPU or a driver.
pub(super) fn checkpoint(frame: &[u8], hold: bool) -> Result<(), Error> {
    if hold {
        notify(HELD)?;
        let _ = std::io::stdin().lock().read(&mut [0]);
        return Err(Error::Dispatch);
    }
    let mut out = std::io::stdout().lock();
    out.write_all(frame)
        .and_then(|()| out.flush())
        .map_err(|_| Error::Dispatch)
}
