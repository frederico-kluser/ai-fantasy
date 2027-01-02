//! HCS1. Each scalar lane owns one guarded page. The parent and worker
//! validate the same fixed layout independently of any domain semantics.
use super::{Error, counter};
use hermeneutic_schema::rule::Refusal;

pub(super) const JOB: u32 = 14;
#[cfg(target_os = "macos")]
pub(super) const READBACK: u32 = 96;

const MAGIC: u32 = 0x3153_4348;
const STRIDE: usize = 4 * 3072;
const GUARD: [u8; 4 * 16] = [0xac; 4 * 16];
const INPUT: usize = 19;
const RECEIPT: usize = 1536;
const OUTPUT: usize = RECEIPT + 3;
const LIMIT: usize = RECEIPT - INPUT;
const END: usize = STRIDE - GUARD.len();
const _: () = assert!(4 * (OUTPUT + LIMIT) == END);

type Page = [u8; STRIDE];
type Payload<'a> = Result<&'a [[u8; 4]], Refusal>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Program {
    Agenda,
    Quality,
    Bulletins,
    Repair,
    Households,
    Practice,
    Shifts,
    Session,
    Parameters,
    Services,
    Authored,
    Futures,
    Stories,
    Delegation,
    Rumors,
    Prices,
    Loans,
    Staging,
    Pickup,
    Turns,
    Goals,
    Appraisal,
    Recall,
    Routines,
    Listeners,
    Biography,
}

impl Program {
    fn decode(tag: u32) -> Result<Self, Error> {
        match tag {
            1 => Ok(Self::Agenda),
            26 => Ok(Self::Quality),
            25 => Ok(Self::Bulletins),
            24 => Ok(Self::Repair),
            23 => Ok(Self::Households),
            22 => Ok(Self::Practice),
            21 => Ok(Self::Shifts),
            20 => Ok(Self::Session),
            18 => Ok(Self::Parameters),
            19 => Ok(Self::Services),
            17 => Ok(Self::Authored),
            16 => Ok(Self::Futures),
            14 => Ok(Self::Stories),
            13 => Ok(Self::Delegation),
            12 => Ok(Self::Rumors),
            9 => Ok(Self::Prices),
            11 => Ok(Self::Loans),
            15 => Ok(Self::Staging),
            8 => Ok(Self::Pickup),
            10 => Ok(Self::Turns),
            7 => Ok(Self::Goals),
            6 => Ok(Self::Appraisal),
            5 => Ok(Self::Recall),
            4 => Ok(Self::Routines),
            3 => Ok(Self::Listeners),
            2 => Ok(Self::Biography),
            _ => Err(Error::Input),
        }
    }
}

pub(super) fn size(rows: u32, width: u32) -> Result<usize, Error> {
    if !(1..=counter::LIMIT as u32).contains(&rows) || !matches!(width, 64 | 128 | 256) {
        return Err(Error::Input);
    }
    Ok(STRIDE * rows as usize)
}

fn initialize(page: &mut Page, tag: u32, payload: &[u32]) {
    page[..GUARD.len()].copy_from_slice(&GUARD);
    page[END..].copy_from_slice(&GUARD);
    let header = [MAGIC, tag, payload.len() as u32].map(u32::to_le_bytes);
    page[GUARD.len()..4 * INPUT].copy_from_slice(header.as_flattened());
    let data = page[4 * INPUT..4 * RECEIPT].as_chunks_mut::<4>().0;
    for (word, value) in data.iter_mut().zip(payload) {
        *word = value.to_le_bytes();
    }
}

fn program(page: &Page) -> Result<Program, Error> {
    let words = page.as_chunks::<4>().0;
    let length = u32::from_le_bytes(words[18]) as usize;
    if page[..GUARD.len()] != GUARD
        || page[END..] != GUARD
        || words[16] != MAGIC.to_le_bytes()
        || length > LIMIT
        || page[4 * (INPUT + length)..END].iter().any(|&b| b != 0)
    {
        return Err(Error::Input);
    }
    Program::decode(u32::from_le_bytes(words[17]))
}

pub(super) struct Frame {
    pub(super) command: [u32; 3],
    pub(super) bytes: Vec<u8>,
    pub(super) program: Program,
}

impl Frame {
    pub(super) fn new(tag: u32, input: &[Vec<u32>], width: u32) -> Result<Self, Error> {
        let rows = u32::try_from(input.len()).map_err(|_| Error::Input)?;
        let size = size(rows, width)?;
        Program::decode(tag)?;
        if input.iter().any(|row| row.len() > LIMIT) {
            return Err(Error::Input);
        }
        let mut bytes = vec![0; size];
        for (page, payload) in bytes.as_chunks_mut::<STRIDE>().0.iter_mut().zip(input) {
            initialize(page, tag, payload);
        }
        Self::admit([JOB, rows, width], bytes)
    }

    pub(super) fn admit(command: [u32; 3], bytes: Vec<u8>) -> Result<Self, Error> {
        let [job, rows, width] = command;
        if job != JOB || bytes.len() != size(rows, width)? {
            return Err(Error::Input);
        }
        let pages = bytes.as_chunks::<STRIDE>().0;
        let (first, rest) = pages.split_first().ok_or(Error::Input)?;
        let selected = program(first)?;
        for page in rest {
            if program(page)? != selected {
                return Err(Error::Input);
            }
        }
        Ok(Self {
            command,
            bytes,
            program: selected,
        })
    }

    pub(super) fn verify<'a>(&self, reply: &'a [u8]) -> Result<Vec<Payload<'a>>, Error> {
        if reply.len() != self.bytes.len() {
            return Err(Error::Verification);
        }
        let pages = self.bytes.as_chunks::<STRIDE>().0;
        let outputs = reply.as_chunks::<STRIDE>().0;
        let mut rows = Vec::with_capacity(pages.len());
        for (i, (input, output)) in pages.iter().zip(outputs).enumerate() {
            let owner = 0x8000_0000 | (i as u32) << 16 | self.command[2];
            rows.push(verify_row(input, output, owner)?);
        }
        Ok(rows)
    }

    pub(super) fn read(&self, reply: &[u8]) -> Result<Vec<Result<Vec<u32>, Refusal>>, Error> {
        let rows = self.verify(reply)?;
        Ok(rows.into_iter().map(|row| row.map(decode)).collect())
    }
}

fn decode(words: &[[u8; 4]]) -> Vec<u32> {
    words.iter().copied().map(u32::from_le_bytes).collect()
}

fn verify_row<'a>(input: &Page, output: &'a Page, owner: u32) -> Result<Payload<'a>, Error> {
    let words = output.as_chunks::<4>().0;
    let status = u32::from_le_bytes(words[RECEIPT + 1]);
    let length = u32::from_le_bytes(words[RECEIPT + 2]) as usize;
    if output[..4 * RECEIPT] != input[..4 * RECEIPT]
        || output[END..] != GUARD
        || words[RECEIPT] != owner.to_le_bytes()
        || length > LIMIT
        || output[4 * (OUTPUT + length)..END].iter().any(|&b| b != 0)
    {
        return Err(Error::Verification);
    }
    match (status, length) {
        (0, _) => Ok(Ok(&words[OUTPUT..OUTPUT + length])),
        (_, 0) => Refusal::decode(status).map(Err).ok_or(Error::Verification),
        _ => Err(Error::Verification),
    }
}

#[cfg(test)]
mod tests;
