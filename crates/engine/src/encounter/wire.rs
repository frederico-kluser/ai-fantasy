//! Structural adapter for one occurrence, including its private hearing copies.
use super::*;

type Header = [u32; 17];
type View = [u32; 10];
type Seat = [u32; 9];
type Bid = [u32; 8];

fn pair(low: u32, high: u32) -> u64 {
    u64::from(low) | (u64::from(high) << 32)
}

impl Participant<'_> {
    fn words(self, at: u64) -> Result<Seat, Error> {
        let p = self.person;
        if p.at() != at || !self.plan.belongs_to(p) {
            return Err(Error::Shape);
        }
        let (intent, target) = match self.plan.intent() {
            Intent::Wait => (0, 0),
            Intent::WalkHome => (1, 0),
            Intent::EatAtHome => (2, 0),
            Intent::AskForFood { person } => (3, person),
            Intent::SeekFood => (4, 0),
        };
        Ok([
            p.id(),
            self.plan.place(),
            self.position,
            intent,
            target,
            p.body().hunger.points,
            p.feeling(Emotion::Anger).ok_or(Error::Shape)?.level,
            p.feeling(Emotion::Fear).ok_or(Error::Shape)?.level,
            p.traits().trust as u32,
        ])
    }
}

impl Meeting {
    pub(super) fn request(self, tick: &Tick, cast: &[Participant<'_>]) -> Result<Call, Error> {
        if cast.len() > 8 || tick.resolved.len() > crate::clock::LIMIT {
            return Err(Error::Shape);
        }
        let at = tick.clock.now;
        let mut words = vec![
            0,
            at as u32,
            (at >> 32) as u32,
            self.origin as u32,
            (self.origin >> 32) as u32,
            self.fact,
            self.place,
            self.food,
            self.speech_phase,
            self.interrupt_phase,
            cast.len() as u32,
        ];
        for member in cast {
            words.extend(member.words(at)?);
        }
        words.push(tick.resolved.len() as u32);
        for resolution in &tick.resolved {
            let e = resolution.event;
            words.extend([
                e.id as u32,
                (e.id >> 32) as u32,
                e.actor,
                e.phase,
                e.priority,
                u32::from(resolution.granted),
                e.due as u32,
                (e.due >> 32) as u32,
            ]);
        }
        Call::new(Rule::Encounter, &words)
    }
}

fn routine(tag: u32, target: u32) -> Result<Option<Intent>, Error> {
    Ok(match (tag, target) {
        (0, 0) => Some(Intent::Wait),
        (1, 0) => Some(Intent::WalkHome),
        (2, 0) => Some(Intent::EatAtHome),
        (3, person) => Some(Intent::AskForFood { person }),
        (4, 0) => Some(Intent::SeekFood),
        (5, 0) => None,
        _ => return Err(Error::Reply),
    })
}

fn occurrence(h: &Header) -> Result<Outcome, Error> {
    let event = pair(h[6], h[7]);
    match h[5] {
        0 => Ok(Outcome::Quiet),
        1 => Ok(Outcome::Spoken {
            event,
            speech: Speech {
                tick: h[3],
                fact: h[4],
                author: u8::try_from(h[8]).map_err(|_| Error::Reply)?,
                targets: match h[9] {
                    0 => None,
                    mask => Some(u8::try_from(mask).map_err(|_| Error::Reply)?),
                },
                act: Act::from_id(h[10]).ok_or(Error::Reply)?,
                tone: Tone::from_id(h[11]).ok_or(Error::Reply)?,
                topic: Topic::Thing(h[12]),
                intensity: h[13],
                volume: Volume::from_id(h[14]).ok_or(Error::Reply)?,
                object: Object::from_id(h[15]),
            },
        }),
        2 => Ok(Outcome::Interrupted { event }),
        _ => Err(Error::Reply),
    }
}

fn view(h: &Header, row: &View) -> Result<Witness, Error> {
    let (tick, fact) = (h[3], h[4]);
    let signal = match row[3] {
        0 => Signal::Threat,
        10 => Signal::Surprise,
        _ => return Err(Error::Reply),
    };
    let hearing = match row[1] {
        0 => Hearing::Absent,
        1 => Hearing::Direct {
            tick,
            fact,
            tone: Some(Tone::from_id(row[2]).ok_or(Error::Reply)?),
        },
        2 => Hearing::Fragment { tick, fact },
        _ => return Err(Error::Reply),
    };
    let perception = (row[1] == 1).then_some(Perception {
        id: pair(h[6], h[7]),
        recipient: row[0],
        source: Some(row[4]),
        subject: row[5],
        signal,
        importance: row[6],
        fidelity: row[7],
        at: pair(h[1], h[2]),
    });
    Ok(Witness {
        hearing,
        perception,
    })
}

impl Encounter {
    pub(super) fn decode(place: u32, values: &[u32]) -> Result<Self, Error> {
        let (h, rows) = values.split_first_chunk::<17>().ok_or(Error::Reply)?;
        let mut cast = Vec::new();
        for row in rows.as_chunks::<10>().0 {
            cast.push(Member {
                id: row[0],
                view: view(h, row)?,
                resume: routine(row[8], row[9])?,
            });
        }
        Ok(Self {
            place,
            at: pair(h[1], h[2]),
            outcome: occurrence(h)?,
            cast,
        })
    }
}

// Never infer a missing witness. Reject a receipt that discloses an out-of-range
// observation, changes identities or claims an event outside the supplied tick.
fn speech(h: &Header, cast: &[Seat], place: u32, food: u32) -> bool {
    let Some(person) = cast.get(h[8] as usize) else {
        return false;
    };
    if person[1] != place || h[12] != food || h[13] != 5000 || !matches!(h[11], 0 | 1 | 5) {
        return false;
    }
    match (person[3], h[10], h[14], h[15]) {
        (4, 2, 1, u32::MAX) => h[9] == 0,
        (3, 7, 0, 0) => {
            let target = h[9].trailing_zeros() as usize;
            h[9].is_power_of_two()
                && cast.get(target).is_some_and(|p| {
                    p[0] == person[4] && p[1] == place && p[2].abs_diff(person[2]) <= 1
                })
        }
        _ => false,
    }
}

fn event(h: &Header, input: &[u32], cast: &[Seat], bids: &[Bid]) -> bool {
    let phase = match h[5] {
        0 => return h[6..16] == [0; 10],
        1 if speech(h, cast, input[6], input[7]) => input[8],
        2 if h[8..16] == [0; 8] => input[9],
        _ => return false,
    };
    bids.iter().any(|e| {
        e[..2] == h[6..8]
            && e[3] == phase
            && e[5] == 1
            && e[6..8] == h[1..3]
            && (h[5] == 2 || e[2] == cast[h[8] as usize][0])
    })
}

fn permitted(h: &Header, speaker: &Seat, listener: &Seat, row: &View) -> bool {
    if row[1] == 0 {
        return row[2..8] == [0; 6];
    }
    if h[5] != 1 || speaker[0] == listener[0] || speaker[1] != listener[1] {
        return false;
    }
    let reach = if h[14] == 0 { 1 } else { 3 };
    let distance = speaker[2].abs_diff(listener[2]);
    match row[1] {
        1 => {
            distance <= reach
                && row[4..8] == [speaker[0], h[12], 3000, 10000]
                && matches!((row[2], row[3]), (0 | 1, 10) | (5, 0))
        }
        2 => distance == reach + 1 && row[2..8] == [0; 6],
        _ => false,
    }
}

fn audience(h: &Header, cast: &[Seat], rows: &[View]) -> bool {
    let Some(speaker) = cast.get(h[8] as usize) else {
        return false;
    };
    for (seat, row) in cast.iter().zip(rows) {
        if seat[0] != row[0] || !permitted(h, speaker, seat, row) {
            return false;
        }
        let active = h[5] == 1 && (seat[0] == speaker[0] || row[1] != 0);
        if (active && row[8..] != [5, 0]) || (!active && row[8..] != seat[3..5]) {
            return false;
        }
    }
    // A spoken act must include a direct receipt by the intended listener.
    h[5] != 1
        || rows
            .iter()
            .enumerate()
            .any(|(i, row)| row[1] == 1 && (h[9] == 0 || h[9] == 1 << i))
}

pub(crate) fn valid_reply(call: &Call, values: &[u32]) -> bool {
    let input = &call.fields[2..];
    let Some((h, rows)) = values.split_first_chunk::<17>() else {
        return false;
    };
    let [
        0,
        lo,
        hi,
        from,
        upper,
        fact,
        _,
        _,
        _,
        _,
        n @ 1..=8,
        data @ ..,
    ] = input
    else {
        return false;
    };
    let Some((cast, rest)) = data.split_at_checked(9 * *n as usize) else {
        return false;
    };
    let Some((&count, bids)) = rest.split_first() else {
        return false;
    };
    let echo = h[..3] == input[..3] && h[4] == *fact && h[16] == *n;
    let tick = pair(*lo, *hi).checked_sub(pair(*from, *upper));
    if !echo || tick != Some(u64::from(h[3])) || rows.len() != 10 * *n as usize {
        return false;
    }
    let cast = cast.as_chunks::<9>().0;
    count <= 16
        && bids.len() == 8 * count as usize
        && event(h, input, cast, bids.as_chunks::<8>().0)
        && audience(h, cast, rows.as_chunks::<10>().0)
}
