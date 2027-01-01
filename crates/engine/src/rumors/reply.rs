//! Decode private rows and submit only device-issued opinion notices.
use super::wire::wide;
use super::*;

fn version(tag: u32) -> Result<Option<Version>> {
    Ok(match tag {
        0 => None,
        1 => Some(Version::Kept),
        2 => Some(Version::Missed),
        3 => Some(Version::Explained),
        _ => return Err(BAD),
    })
}

fn style(tag: u32) -> Result<Option<Style>> {
    Ok(match tag {
        0 => None,
        1 => Some(Style::Quote),
        2 => Some(Style::Anonymous),
        3 => Some(Style::Omit),
        4 => Some(Style::Mistake),
        5 => Some(Style::Lie),
        6 => Some(Style::Retract),
        7 => Some(Style::Correct),
        _ => return Err(BAD),
    })
}

fn change(tag: u32) -> Result<Option<Change>> {
    Ok(match tag {
        0 => None,
        1 => Some(Change::Kept),
        2 => Some(Change::Missed),
        3 => Some(Change::Explained),
        6 => Some(Change::Withdrawn),
        _ => return Err(BAD),
    })
}

pub(super) fn message(input: &[u32; 29], out: &[u32]) -> Result<[u32; 18]> {
    let body: [u32; 18] = out.try_into().map_err(|_| BAD)?;
    if body[..4] != input[21..25] || body[4] != input[28] || body[10..] != input[11..19] {
        return Err(BAD);
    }
    if body[8] != input[20] || body[9] != input[3] || !(3000..=8000).contains(&body[7]) {
        return Err(BAD);
    }
    if body[6] != NONE && (body[6] != input[7] || body[7] < 5000 || body[4] == 2) {
        return Err(BAD);
    }
    if (version(body[5])?.is_none()) != (style(body[4])? == Some(Style::Retract)) {
        return Err(BAD);
    }
    Ok(body)
}

fn receipt(row: &[u32; ROW], id: u32, weight: u32) -> Result<Receipt> {
    if weight > 10000 || row[22] >= id || !(3000..=10000).contains(&row[7]) {
        return Err(BAD);
    }
    let speaker = (row[4] != 0).then_some(row[3]);
    let source = (row[6] != NONE).then_some(row[6]);
    if speaker.is_some() && source.is_some() && (row[4] == 2 || row[7] < 5000) {
        return Err(BAD);
    }
    Ok(Receipt {
        id,
        at: row[2],
        speaker,
        source,
        version: version(row[5])?,
        target: (row[22] != 0).then_some(row[22]),
        fidelity: row[7],
        weight,
    })
}

fn memory(owner: u32, id: u32, row: [u32; ROW], weight: u32) -> Result<Memory> {
    let copy = receipt(&row, id, weight)?;
    let incident = wide(&row, 13);
    let trace = Trace {
        owner,
        id,
        fact: wide(&row, 0),
        at: row[2],
        root: (row[10], wide(&row, 11)),
        previous: copy.speaker.map(|author| (author, row[8])),
        occurrence: (incident != u64::MAX).then_some(incident),
        style: style(row[4])?,
    };
    Ok(Memory { copy, trace, row })
}

pub(super) struct Journal {
    pub(super) memories: Vec<Memory>,
    notices: Vec<(u32, Notice)>,
    accepted: Option<Version>,
    weights: [u32; 3],
    origins: u32,
}

fn shape(words: &[u32], header: &[u32; 6], tail: &[u32]) -> Result<usize> {
    let n = header[0] as usize;
    if n > LIMIT || tail.len() != 3 * n || header[5] > header[0] {
        return Err(BAD);
    }
    if header[2..5].iter().any(|&v| v > 160000) {
        return Err(BAD);
    }
    let end = HEAD + n * ROW;
    if end > words.len() || !(words.len() - end).is_multiple_of(ROW) {
        return Err(BAD);
    }
    if end < words.len() && words[end + 2] <= words[1] {
        return Err(BAD);
    }
    Ok(end)
}

pub(super) fn journal(words: &[u32], out: &[u32]) -> Result<Journal> {
    let (header, tail) = out.split_first_chunk::<6>().ok_or(BAD)?;
    let end = shape(words, header, tail)?;
    let mut memories = Vec::new();
    let mut notices = Vec::new();
    let address = wire::address(words);
    let rows = words[HEAD..end].as_chunks::<ROW>().0;
    for (row, reply) in rows.iter().zip(tail.as_chunks::<3>().0) {
        let receipt = memories.len() as u32 + 1;
        if row[2] > words[1] || reply[1] > 1 {
            return Err(BAD);
        }
        memories.push(memory(address.observer, receipt, *row, reply[0])?);
        if let Some(change) = change(reply[2])? {
            let id = notices.len() as u32 + 1;
            notices.push((
                receipt,
                Notice {
                    id,
                    at: row[2],
                    address,
                    change,
                },
            ));
        }
    }
    Ok(Journal {
        memories,
        notices,
        accepted: version(header[1])?,
        weights: [header[2], header[3], header[4]],
        origins: header[5],
    })
}

impl Journal {
    pub(super) fn assess(&self, gpu: &LocalGpu, words: &[u32], block: u32) -> Result<Reading> {
        let mut opinion =
            Opinion::open(gpu, wire::address(words), words[7], words[6] as i32, block)?;
        let mut decision = None;
        for &(receipt, notice) in &self.notices {
            let before = opinion.state().revised.answer;
            let update = opinion.receive(gpu, notice, block)?;
            decision = Some(Decision {
                receipt,
                before,
                after: update.judgment.revised.answer,
                delta: update.delta,
            });
        }
        Ok(Reading {
            accepted: self.accepted,
            weights: self.weights,
            origins: self.origins,
            judgment: opinion.state(),
            decision,
        })
    }
}
