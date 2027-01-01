//! HCS1 framing. A fact carries its clock location and private provenance.
use super::*;
use crate::clock::Tick;

const F: usize = 14;
const R: usize = 7;
const LIMIT: usize = 64;
const REPLY: Error = Error::Device(SocietyError::Reply);

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Data {
    facts: Vec<[u32; F]>,
    notices: Vec<[u32; R]>,
}

fn optional(word: u32) -> Option<u32> {
    (word != NONE).then_some(word)
}

fn encode(value: Option<u32>) -> Result<u32, Error> {
    if value == Some(NONE) {
        return Err(Error::Format);
    }
    Ok(value.unwrap_or(NONE))
}

fn fact_row(f: Fact, branch: u32, rev: u32, tick: &Tick) -> Result<[u32; F], Error> {
    let (seq, res) = tick
        .resolved
        .iter()
        .enumerate()
        .find(|(_, r)| r.event.id == u64::from(f.event))
        .ok_or(Error::Format)?;
    if !res.granted || res.event.actor != f.actor || res.event.due != tick.clock.now {
        return Err(Error::Format);
    }
    Ok([
        f.event,
        branch,
        rev,
        tick.clock.now as u32,
        res.event.phase,
        f.kind as u32,
        f.place,
        f.until,
        f.actor,
        encode(f.target)?,
        encode(f.organization)?,
        encode(f.amount)?,
        encode(f.cause)?,
        seq as u32,
    ])
}

impl Data {
    pub(super) fn append(
        &mut self,
        journal: &Journal,
        branch: u32,
        facts: Vec<Fact>,
        notices: Vec<Notice>,
    ) -> Result<(), Error> {
        if facts.len() > LIMIT - self.facts.len() || notices.len() > LIMIT - self.notices.len() {
            return Err(Error::Capacity);
        }
        let tick = journal.latest();
        if tick.clock.now >= u64::from(NONE) {
            return Err(Error::Format);
        }
        let revision = journal.revision() as u32;
        for fact in facts {
            self.facts.push(fact_row(fact, branch, revision, tick)?);
        }
        for n in notices {
            self.notices.push([
                n.event,
                revision,
                tick.clock.now as u32,
                n.reader,
                n.fields,
                u32::from(n.direct),
                n.fidelity,
            ]);
        }
        Ok(())
    }

    pub(super) fn encode(&self, words: &mut Vec<u32>) {
        words.extend([self.facts.len() as u32, self.notices.len() as u32]);
        words.extend_from_slice(self.facts.as_flattened());
        words.extend_from_slice(self.notices.as_flattened());
    }

    pub(super) fn decode(words: &[u32]) -> Result<Self, Error> {
        let Some((&[nf, nr], body)) = words.split_first_chunk::<2>() else {
            return Err(Error::Format);
        };
        let (nf, nr) = (nf as usize, nr as usize);
        if nf > LIMIT || nr > LIMIT || body.len() != nf * F + nr * R {
            return Err(Error::Format);
        }
        let (facts, notices) = body.split_at(nf * F);
        Ok(Self {
            facts: facts.as_chunks::<F>().0.to_vec(),
            notices: notices.as_chunks::<R>().0.to_vec(),
        })
    }

    pub(super) fn origins(&self) -> Result<Vec<Origin>, Error> {
        self.facts
            .iter()
            .map(|fact| Origin::read(fact, true)?.ok_or(REPLY))
            .collect()
    }

    // Check the serialized references against freshly replayed clock decisions.
    pub(super) fn bind(&self, journal: &Journal) -> Result<(), Error> {
        let tick = |rev: u32, at: u32| {
            let index = rev.checked_sub(1).ok_or(Error::Format)?;
            let tick = &journal
                .records()
                .get(index as usize)
                .ok_or(Error::Format)?
                .tick;
            if tick.clock.now != u64::from(at) {
                return Err(Error::Format);
            }
            Ok(tick)
        };
        for f in &self.facts {
            let decision = tick(f[2], f[3])?
                .resolved
                .get(f[13] as usize)
                .ok_or(Error::Format)?;
            let event = decision.event;
            if !decision.granted
                || event.id != u64::from(f[0])
                || event.actor != f[8]
                || event.phase != f[4]
                || event.due != u64::from(f[3])
            {
                return Err(Error::Format);
            }
        }
        for r in &self.notices {
            tick(r[1], r[2])?;
        }
        Ok(())
    }

    fn request(&self, journal: &Journal, cut: usize) -> Vec<u32> {
        let mut words = vec![0; 13];
        words[1] = journal.revision() as u32;
        words[2] = journal.latest().clock.now as u32;
        words[3] = cut as u32;
        self.encode(&mut words);
        words
    }

    pub(super) fn confirm(
        &self,
        gpu: &LocalGpu,
        journal: &Journal,
        cut: usize,
        block: u32,
    ) -> Result<Arc<Self>, Error> {
        let words = self.request(journal, cut);
        let output = gpu.resolve(Program::Biography, &words, block)?;
        let data = Self::decode(&output).map_err(|_| REPLY)?;
        if !prefix(&self.facts, &data.facts, cut, 2)
            || !prefix(&self.notices, &data.notices, cut, 1)
        {
            return Err(REPLY);
        }
        Ok(Arc::new(data))
    }
}

// Validate the received contiguous range. Selection itself runs on device.
fn prefix<const N: usize>(source: &[[u32; N]], copy: &[[u32; N]], cut: usize, slot: usize) -> bool {
    source.starts_with(copy)
        && copy.last().is_none_or(|r| r[slot] as usize <= cut)
        && source
            .get(copy.len())
            .is_none_or(|r| r[slot] as usize > cut)
}

impl Filter {
    fn words(self) -> [u32; 3] {
        match self {
            Self::All => [0, 0, 0],
            Self::Person(id) => [1, id, 0],
            Self::Role(Role::Actor, id) => [2, id, 0],
            Self::Role(Role::Target, id) => [3, id, 0],
            Self::Role(Role::Organization, id) => [4, id, 0],
            Self::Pair(a, b) => [5, a, b],
            Self::Place(id) => [6, id, 0],
            Self::Cause(id) => [7, id, 0],
        }
    }
}

impl Origin {
    fn read(raw: &[u32; F], technical: bool) -> Result<Option<Self>, Error> {
        let &[event, branch, revision, _, phase, .., cause, sequence] = raw;
        if !technical {
            if [event, branch, revision, phase, cause, sequence] != [NONE; 6] {
                return Err(REPLY);
            }
            return Ok(None);
        }
        if event == NONE || branch == NONE || revision == 0 || raw[8] == NONE {
            return Err(REPLY);
        }
        Ok(Some(Origin {
            event,
            branch,
            revision,
            phase,
            sequence,
            cause: optional(cause),
        }))
    }
}

impl Row {
    fn read(raw: &[u32; F], technical: bool) -> Result<Self, Error> {
        let kind = match raw[5] {
            1 => Kind::Stay,
            2 => Kind::Hire,
            _ => return Err(REPLY),
        };
        if raw[3] >= raw[7] || raw[6] == NONE {
            return Err(REPLY);
        }
        Ok(Self {
            origin: Origin::read(raw, technical)?,
            kind,
            at: raw[3],
            until: raw[7],
            place: raw[6],
            actor: optional(raw[8]),
            target: optional(raw[9]),
            organization: optional(raw[10]),
            amount: optional(raw[11]),
        })
    }
}

impl Session<'_> {
    pub(super) fn request(&self, q: Query, skip: u32) -> Vec<u32> {
        let journal = &self.book.journal;
        let mut words = self.book.root.request(journal, journal.revision());
        let [tag, x, y] = q.filter.words();
        words[0] = 1;
        words[4..13].copy_from_slice(&[
            self.reader,
            q.from,
            q.until,
            q.as_of,
            tag,
            x,
            y,
            skip,
            q.limit,
        ]);
        words
    }

    pub(super) fn decode(
        &self,
        output: &[u32],
        query: Query,
        skip: u32,
    ) -> Result<HistoryPage, Error> {
        let (&more, body) = output.split_first().ok_or(REPLY)?;
        let (chunks, tail) = body.as_chunks::<F>();
        let count = chunks.len() as u32;
        if !tail.is_empty()
            || count > query.limit
            || more > 1
            || (more == 1 && count != query.limit)
        {
            return Err(REPLY);
        }
        let rows = chunks
            .iter()
            .map(|r| Row::read(r, self.reader == NONE))
            .collect::<Result<_, _>>()?;
        let next = (more == 1).then(|| Cursor {
            root: Arc::downgrade(&self.book.root),
            reader: self.reader,
            query,
            skip: skip + count,
        });
        Ok(HistoryPage { rows, next })
    }
}
