//! A separate, bounded pipe protocol for event-level publication. Both
//! endpoints bind the request to the reviewed image and exact geometry.
use super::{Action, Case, Error, FRAME, Job, Ready, Receipt, publication};
use crate::device::link::{Fault, Stage};
use std::io::{Read, Write};

const MAGIC: &[u8; 4] = b"HCG7";

pub(super) fn send(
    mut pipe: impl Write,
    digest: &[u8; 64],
    job: Job,
    case: Case,
) -> std::io::Result<()> {
    pipe.write_all(MAGIC)?;
    pipe.write_all(digest)?;
    pipe.write_all(&(case as u32).to_le_bytes())?;
    pipe.write_all(&job.block().to_le_bytes())?;
    pipe.flush()
}

fn take<const N: usize>(pipe: &mut impl Read) -> Result<[u8; N], Error> {
    let mut bytes = [0; N];
    pipe.read_exact(&mut bytes).map_err(|_| Error::Protocol)?;
    Ok(bytes)
}

pub(super) struct Peer<R, W> {
    input: R,
    output: W,
    case: Case,
    denied: Option<u32>,
}

impl<R: Read, W: Write> Peer<R, W> {
    pub(super) fn new(case: Case, input: R, output: W) -> Self {
        Self {
            input,
            output,
            case,
            denied: None,
        }
    }

    fn exchange(&mut self, tag: u8, event: u32, frame: &[u8]) -> Result<bool, Error> {
        let key = u8::try_from(event).map_err(|_| Error::Protocol)?;
        self.output
            .write_all(&[tag, key])
            .and_then(|()| self.output.write_all(frame))
            .and_then(|()| self.output.flush())
            .map_err(|_| Error::Protocol)?;
        if tag == b'A' {
            return Ok(true);
        }
        // A held acknowledgment never becomes a new authorization, even
        // if a malformed parent writes to the pipe before terminating us.
        match take::<2>(&mut self.input)? {
            [b'Y', n] if tag != b'F' && key == n => Ok(true),
            [b'N', n] if tag == b'P' && key == n => {
                self.denied = Some(event);
                Ok(false)
            }
            _ => Err(Error::Protocol),
        }
    }

    pub(super) fn act(&mut self, action: Action<'_>) -> bool {
        match action {
            Action::Reserve => self.exchange(b'R', 0, &[]),
            Action::Grant(n) => self.exchange(b'P', n, &[]),
            Action::Ack(47, _) if self.case == Case::Frozen => self.exchange(b'F', 47, &[]),
            Action::Ack(n, frame) => self.exchange(b'A', n, frame),
        }
        .unwrap_or(false)
    }

    fn finish(&mut self, job: Job, result: Result<Receipt, Fault>) -> Result<(), Error> {
        let launches = match &result {
            Ok(r) if self.case == Case::Control => {
                job.verify(&r.bytes, &r.progress)
                    .map_err(|_| Error::Protocol)?;
                r.progress.program.launches
            }
            Err(f) if stopped(f) => {
                let p = f.progress;
                if !p.program.matches(p, true) || self.denied != Some(p.program.launches + 1) {
                    return Err(Error::Protocol);
                }
                p.program.launches
            }
            _ => return Err(Error::Protocol),
        };
        self.output
            .write_all(&[b'D', launches as u8])
            .map_err(|_| Error::Protocol)?;
        Receipt::send(result, &mut self.output).map_err(|_| Error::Protocol)?;
        // Keep the same process and cgroup alive for the final monitor reading.
        if take::<2>(&mut self.input)? != [b'Q', launches as u8] {
            return Err(Error::Protocol);
        }
        Ok(())
    }
}

fn stopped(fault: &Fault) -> bool {
    fault.step == Stage::Permit
        && fault.code == -1
        && fault.cleanup == [0; 3]
        && fault.progress.valid(true)
}

/// Run one event-supervised HCPR request in the selected isolated child.
/// Every successful ACK carries the complete verified GPU snapshot.
///
/// # Errors
/// Reject malformed commands, real driver errors and incomplete release.
pub fn serve(ready: Ready, mut input: impl Read, output: impl Write) -> Result<(), Error> {
    if &take::<4>(&mut input)? != MAGIC {
        return Err(Error::Protocol);
    }
    let digest = take(&mut input)?;
    let case =
        Case::try_from(u32::from_le_bytes(take(&mut input)?)).map_err(|_| Error::Protocol)?;
    let job = publication(u32::from_le_bytes(take(&mut input)?))?;
    let mut peer = Peer::new(case, input, output);
    let result = ready.supervised(
        &digest,
        (job, Some(&mut |action| peer.act(action))),
        &[],
        || false,
    );
    peer.finish(job, result)
}

pub(super) enum Packet {
    Reserve,
    Grant(u32),
    Ack(u32, [u8; FRAME]),
    Frozen,
    Eof,
    Done(u32, Option<Receipt>),
}

impl Packet {
    pub(super) fn read(job: Job, input: &mut impl Read) -> Result<Self, Error> {
        match take::<2>(input)? {
            [b'R', 0] => Ok(Self::Reserve),
            [b'P', n @ 1..=64] => Ok(Self::Grant(n.into())),
            [b'A', n @ 1..=64] => Ok(Self::Ack(n.into(), take(input)?)),
            [b'F', 47] => Ok(Self::Frozen),
            [b'D', n @ 1..=64] => {
                let proof = match Receipt::receive(job, &mut *input) {
                    Ok(receipt) => Some(receipt),
                    Err(f) if stopped(&f) => None,
                    _ => return Err(Error::Protocol),
                };
                Ok(Self::Done(n.into(), proof))
            }
            _ => Err(Error::Protocol),
        }
    }
}
