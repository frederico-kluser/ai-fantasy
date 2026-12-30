//! The private pipe contains no CUDA handles, filenames or free text.
use super::{EXPECTED, Fault, MIN_FREE, NOT_FOUND, Receipt, Stage};
use crate::device::probe::{Job, Progress};
use std::io::{Read, Write};

const STAGES: [Stage; 33] = [
    Stage::Protocol,
    Stage::Create,
    Stage::Memory,
    Stage::Load,
    Stage::Entry,
    Stage::Binary,
    Stage::Missing,
    Stage::Unload,
    Stage::Destroy,
    Stage::Idle,
    Stage::Parameters,
    Stage::Permit,
    Stage::Allocate,
    Stage::Upload,
    Stage::StartEvent,
    Stage::EndEvent,
    Stage::Start,
    Stage::Submit,
    Stage::End,
    Stage::Wait,
    Stage::Timing,
    Stage::Download,
    Stage::Drain,
    Stage::CloseEnd,
    Stage::CloseStart,
    Stage::Free,
    Stage::Deadline,
    Stage::Uploaded,
    Stage::Stream,
    Stage::Finish,
    Stage::InjectedWait,
    Stage::CloseStream,
    Stage::InjectedCapacity,
];

fn encode(i: i32) -> u64 {
    u64::from(i as u32)
}
fn decode(v: u64) -> Result<i32, Fault> {
    u32::try_from(v)
        .map(|i| i as i32)
        .map_err(|_| Fault::protocol())
}

const VERSION: u64 = 3;
const MAX_REPLY: usize = hermeneutic_schema::batch::LIMIT;
const WORDS: usize = 24;
type Frame = [u64; WORDS];

fn store(p: super::Progress, w: &mut Frame) {
    w[10] = p.free;
    w[11] = p.submitted.into();
    w[12] = p.confirmed.into();
    w[13] = p.gpu_ns;
    w[14] = p.wall_us;
    w[15..20].copy_from_slice(&p.release.map(encode));
    w[21] = p.created.into();
    w[22] = p.closed.into();
    w[23] = p.fallback.into();
}

fn progress(w: &Frame) -> Result<super::Progress, Fault> {
    if w[11] > 1 || w[12] > w[11] || w[21] > 63 || w[22] & !w[21] != 0 || w[23] > 1 {
        return Err(Fault::protocol());
    }
    Ok(super::Progress {
        program: Default::default(),
        free: w[10],
        submitted: w[11] == 1,
        confirmed: w[12] == 1,
        gpu_ns: w[13],
        wall_us: w[14],
        release: [
            decode(w[15])?,
            decode(w[16])?,
            decode(w[17])?,
            decode(w[18])?,
            decode(w[19])?,
        ],
        created: w[21] as u8,
        closed: w[22] as u8,
        fallback: w[23] == 1,
    })
}

fn failure(w: &Frame) -> Result<Fault, Fault> {
    if w[9] != 0 || w[20] != 0 {
        return Err(Fault::protocol());
    }
    let step = STAGES
        .iter()
        .find(|s| **s as u64 == w[1])
        .ok_or_else(Fault::protocol)?;
    let mut progress = progress(w)?;
    if *step == Stage::InjectedCapacity {
        progress.program.launches = u32::try_from(w[6]).map_err(|_| Fault::protocol())?;
        progress.program.gpu_ns = w[7];
        progress.program.wall_us = w[8];
    } else if w[6..9] != [0; 3] {
        return Err(Fault::protocol());
    }
    Ok(Fault {
        step: *step,
        code: decode(w[2])?,
        cleanup: [decode(w[3])?, decode(w[4])?, decode(w[5])?],
        progress,
    })
}

fn success(w: &Frame, job: Job) -> Result<Progress, Fault> {
    if w[5] != 0 || w[6] < MIN_FREE || w[7] < MIN_FREE {
        return Err(Fault::protocol());
    }
    if decode(w[8])? != EXPECTED || decode(w[9])? != NOT_FOUND {
        return Err(Fault::protocol());
    }
    let mut p = progress(w)?;
    p.program.launches = u32::try_from(w[2]).map_err(|_| Fault::protocol())?;
    p.program.gpu_ns = w[3];
    p.program.wall_us = w[4];
    if !p.program.matches(p, job.sequence()) {
        return Err(Fault::protocol());
    }
    if job.inject_sync()
        || job.capacity_injection() != 0
        || w[20] != job.size() as u64
        || !p.valid(job.count() != 0)
    {
        return Err(Fault::protocol());
    }
    Ok(p)
}

fn failed_for(w: &Frame, job: Job) -> Result<Fault, Fault> {
    let f = failure(w)?;
    if f.step == Stage::InjectedWait
        && (!job.inject_sync()
            || f.code != -8
            || !f.progress.submitted
            || f.progress.confirmed
            || !f.progress.fallback)
    {
        return Err(Fault::protocol());
    }
    if f.step == Stage::InjectedCapacity && !capacity_abort(f, job.capacity_injection()) {
        return Err(Fault::protocol());
    }
    Ok(f)
}

// Only an explicitly requested control may claim the injected status.
// Earlier failures own at most the page. Later failures completed COUNT.
fn capacity_abort(f: Fault, injection: u32) -> bool {
    let p = f.progress;
    if injection == 0 || f.code != -600 - injection as i32 || f.cleanup != [0; 3] {
        return false;
    }
    if injection >= 4 {
        return p.valid(true) && p.program.launches == 1 && p.program.matches(p, true);
    }
    let mask = if injection == 1 { 3 } else { 7 };
    p.free >= MIN_FREE
        && p == Progress {
            created: mask,
            closed: mask,
            free: p.free,
            ..Progress::default()
        }
}

impl Receipt {
    /// Send a bounded result and the status of each owned resource.
    ///
    /// # Errors
    ///
    /// Fail if any portion is lost or exceeds the readback bound.
    pub fn send(result: Result<Self, Fault>, mut pipe: impl Write) -> std::io::Result<()> {
        let mut frame = [0_u64; WORDS];
        frame[0] = VERSION;
        let bytes = match result {
            Ok(r) => {
                if r.bytes.len() > MAX_REPLY {
                    return Err(std::io::ErrorKind::InvalidInput.into());
                }
                frame[6] = r.context_free;
                frame[7] = r.module_free;
                frame[8] = encode(EXPECTED);
                frame[9] = encode(NOT_FOUND);
                let summary = r.progress.program;
                frame[2] = u64::from(summary.launches);
                frame[3] = summary.gpu_ns;
                frame[4] = summary.wall_us;
                store(r.progress, &mut frame);
                frame[20] = r.bytes.len() as u64;
                r.bytes
            }
            Err(f) => {
                frame[1] = f.step as u64;
                frame[2] = encode(f.code);
                frame[3..6].copy_from_slice(&f.cleanup.map(encode));
                if f.step == Stage::InjectedCapacity {
                    let summary = f.progress.program;
                    frame[6..9].copy_from_slice(&[
                        summary.launches.into(),
                        summary.gpu_ns,
                        summary.wall_us,
                    ]);
                }
                store(f.progress, &mut frame);
                Vec::new()
            }
        };
        pipe.write_all(frame.map(u64::to_le_bytes).as_flattened())?;
        pipe.write_all(&bytes)?;
        pipe.flush()
    }

    /// Receive an operation result. Compare its contents against the job
    /// independently before reporting success.
    ///
    /// # Errors
    ///
    /// Reject incomplete messages, late failures and invalid telemetry.
    pub fn receive(job: Job, mut pipe: impl Read) -> Result<Self, Fault> {
        let mut data = [[0; 8]; WORDS];
        pipe.read_exact(data.as_flattened_mut())
            .map_err(|_| Fault::protocol())?;
        let w = data.map(u64::from_le_bytes);
        if w[0] != VERSION {
            return Err(Fault::protocol());
        }
        if w[1] != 0 {
            return Err(failed_for(&w, job)?);
        }
        let progress = success(&w, job)?;
        // Never allocate a length supplied by the worker. The local, validated
        // request bounds the allocation and the reply must agree exactly.
        let mut bytes = vec![0; job.size()];
        pipe.read_exact(&mut bytes).map_err(|_| Fault::protocol())?;
        Ok(Self {
            context_free: w[6],
            module_free: w[7],
            progress,
            bytes,
        })
    }
}
