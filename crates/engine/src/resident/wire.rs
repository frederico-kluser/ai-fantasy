//! Fixed-width transport and receipt checks. All evolution runs on the device.
use super::*;

const COPY: usize = 11;
const HEADER: usize = 57;

fn join(lo: u32, hi: u32) -> u64 {
    u64::from(lo) | (u64::from(hi) << 32)
}

impl Traits {
    fn words(self) -> [u32; 10] {
        [
            self.courage,
            self.empathy,
            self.trust,
            self.pride,
            self.temper,
            self.honesty,
            self.sociability,
            self.humor,
            self.self_control,
            self.romantic_boldness,
        ]
        .map(|x| x as u32)
    }
}

impl Perception {
    fn words(self) -> [u32; COPY] {
        [
            self.id as u32,
            (self.id >> 32) as u32,
            self.recipient,
            self.source.is_some() as u32,
            self.source.unwrap_or(0),
            self.subject,
            self.signal as u32,
            self.importance,
            self.fidelity,
            self.at as u32,
            (self.at >> 32) as u32,
        ]
    }
}

impl Interval<'_> {
    pub(super) fn request(&self, until: u64, incoming: &[Perception]) -> Result<Call, Error> {
        if incoming.len() > WINDOW {
            return Err(Error::Shape);
        }
        let p = self.person;
        let mut fields = vec![
            p.id,
            p.at as u32,
            (p.at >> 32) as u32,
            until as u32,
            (until >> 32) as u32,
            self.activity as u32,
            1,
        ];
        fields.extend(p.traits.words());
        fields.push(4);
        let b = p.body;
        for need in [b.fatigue, b.hunger, b.thirst, b.hygiene] {
            fields.extend([need.points, need.remainder]);
        }
        let tracks = p.feelings.as_slice().as_flattened();
        fields.push(tracks.len() as u32);
        fields.extend(tracks.iter().flat_map(|t| [t.origin, t.age]));
        for list in [p.memories(), incoming] {
            fields.push(list.len() as u32);
            fields.extend(list.iter().flat_map(|e| e.words()));
        }
        Call::new(Rule::Resident, &fields)
    }
}

fn echoes(input: &[u32], records: &[u32], owner: u32) -> bool {
    let Some((&n, rest)) = input.split_first() else {
        return false;
    };
    let Some((old, rest)) = rest.split_at_checked((n as usize).saturating_mul(COPY)) else {
        return false;
    };
    let Some((&m, new)) = rest.split_first() else {
        return false;
    };
    if n > WINDOW as u32 || m > WINDOW as u32 || new.len() != m as usize * COPY {
        return false;
    }
    // Check one-to-one transport in reverse, including any eviction at capacity.
    let submitted = old
        .as_chunks::<COPY>()
        .0
        .iter()
        .chain(new.as_chunks::<COPY>().0)
        .rev()
        .filter(|record| record[2] == owner)
        .take(WINDOW);
    records.as_chunks::<COPY>().0.iter().rev().eq(submitted)
}

fn valid_track((axis, &[origin, age, level, base]): (usize, &[u32; 4])) -> bool {
    let age_limit = match axis {
        5 => 25_200,
        9 => 201_600,
        10 => 2_419_200,
        _ => 604_800,
    };
    origin <= 10000 && age <= age_limit && level <= 10000 && base <= 3000
}

fn shape(header: &[u32; HEADER]) -> bool {
    let needs = header[3..11].as_chunks::<2>().0;
    let tracks = header[11..55].as_chunks::<4>().0;
    needs
        .iter()
        .all(|&[p, r]| p <= 10000 && r < 3600 && (p < 10000 || r == 0))
        && tracks.iter().enumerate().all(valid_track)
        && header[55] <= 2
}

// Preserve device-selected order. Each private copy must come from this request.
pub(crate) fn valid_reply(call: &Call, values: &[u32]) -> bool {
    let Some((head, rows)) = values.split_first_chunk::<HEADER>() else {
        return false;
    };
    let Some((source, rest)) = call.fields[2..].split_first_chunk::<27>() else {
        return false;
    };
    if !matches!(source[26], 0 | 11) || head[56] > WINDOW as u32 || !shape(head) {
        return false;
    }
    let Some(memories) = rest.get(source[26] as usize * 2..) else {
        return false;
    };
    source[0] == head[0]
        && source[3..5] == head[1..3]
        && rows.len() == head[56] as usize * COPY
        && echoes(memories, rows, head[0])
}

fn read_body(row: &[u32]) -> Body {
    let need = |i: usize| Need {
        points: row[i],
        remainder: row[i + 1],
    };
    Body {
        fatigue: need(3),
        hunger: need(5),
        thirst: need(7),
        hygiene: need(9),
    }
}

fn tracks(row: &[u32]) -> [Feeling; TRACKS] {
    std::array::from_fn(|i| {
        let j = 11 + i * 4;
        Feeling {
            origin: row[j],
            age: row[j + 1],
            level: row[j + 2],
            baseline: row[j + 3],
        }
    })
}

fn from_reply(
    person: &Resident,
    words: &[u32],
    incoming: &[Perception],
) -> Result<Resident, Error> {
    let (head, rows) = words.split_first_chunk::<HEADER>().ok_or(Error::Reply)?;
    let tension = match head[55] {
        0 => Tension::None,
        1 => Tension::Tense,
        2 => Tension::Marked,
        _ => return Err(Error::Reply),
    };
    let mut memories = Vec::new();
    for row in rows.as_chunks::<COPY>().0 {
        let entry = person
            .memories
            .iter()
            .chain(incoming)
            .find(|e| e.words() == *row)
            .ok_or(Error::Reply)?;
        memories.push(*entry);
    }
    Ok(Resident {
        id: head[0],
        at: join(head[1], head[2]),
        traits: person.traits,
        body: read_body(head),
        feelings: Some(tracks(head)),
        tension: Some(tension),
        memories,
    })
}

pub(super) fn unpack(
    rows: &[Interval<'_>],
    replies: &[Decision],
    incoming: &[Perception],
) -> Result<Vec<Resident>, ResidentError> {
    if rows.len() != replies.len() {
        return Err(Error::Reply.into());
    }
    let mut snapshots = Vec::with_capacity(rows.len());
    for (i, (row, reply)) in rows.iter().zip(replies).enumerate() {
        if let Some(reason) = reply.refusal {
            return Err(ResidentError::Refused(i, reason));
        }
        snapshots.push(from_reply(row.person, &reply.values, incoming)?);
    }
    Ok(snapshots)
}

// The complete private continuation, including the levels normally omitted
// from a request because the device derives them again from origin and age.
pub(crate) fn checkpoint(person: &Resident) -> Result<Vec<u32>, Error> {
    let call = person.during(Activity::Wait).request(person.at, &[])?;
    let mut fields = call.fields[2..].to_vec();
    let tracks = person.feelings.as_ref().ok_or(Error::Shape)?;
    fields.extend(tracks.iter().flat_map(|t| [t.level, t.baseline]));
    fields.push(match person.tension {
        Some(Tension::None) => 0,
        Some(Tension::Tense) => 1,
        Some(Tension::Marked) => 2,
        None => return Err(Error::Shape),
    });
    Ok(fields)
}

// Fixed private records for cross-module transport tests only.
#[cfg(test)]
pub(crate) fn sample(id: u32, at: u64, hunger: Need, memories: &[Perception]) -> Resident {
    let mut words = vec![
        id,
        at as u32,
        (at >> 32) as u32,
        0,
        0,
        hunger.points,
        hunger.remainder,
    ];
    words.resize(HEADER - 1, 0);
    words.push(memories.len() as u32);
    words.extend(memories.iter().flat_map(|p| p.words()));
    let person = Resident::new(id, at, Traits::default());
    from_reply(&person, &words, memories).unwrap()
}
