//! Acoustic projections for one resolved act. Keep [Audience] with the world
//! owner and provide a witness only their own detached [Hearing].

use crate::{
    Error, LocalGpu,
    scene::{
        Act,
        dialogue::{Hearing, Speech},
    },
    society::{
        Program,
        SocietyError::{self, Reply},
    },
    world_map::WorldMap,
};

#[cfg(test)]
mod tests;

/// Location on the declared local axis at the instant of the act.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Presence {
    /// Persistent person ID. Zero is valid.
    pub person: u32,
    /// Place ID from the map.
    pub place: u32,
    /// Distance in whole metres from this place's local origin.
    pub position: u32,
    /// Whether the person is listening to this conversation.
    pub attentive: bool,
}

/// Acoustic barrier codes shared with the scene grid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Barrier {
    /// Blocks normal voices and whispers.
    ClosedDoor = 3,
    /// Reduces the range of a normal voice.
    Window = 4,
    /// Blocks normal voices and whispers and weakens shouts.
    Wall = 6,
}

/// A barrier applies only between two positions in the same place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Obstacle {
    /// Place ID from the map.
    pub place: u32,
    /// Position in whole metres on the same local axis as the occupants.
    pub position: u32,
    /// Type of obstacle. Omit an open door.
    pub kind: Barrier,
}

/// Snapshot of explicitly declared acoustic geometry. A route is never a channel.
#[derive(Clone, Copy)]
pub struct Acoustics<'a> {
    /// Imported places. Construction and travel data are unaffected.
    pub map: WorldMap<'a>,
    /// Each present person, including the entire cast, exactly once.
    pub people: &'a [Presence],
    /// Current obstructions in the snapshot.
    pub barriers: &'a [Obstacle],
    /// Combined noise in basis points.
    pub noise: u32,
}

/// Candidate selection. Both paths run entirely on the GPU.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Search {
    /// Look up adjacent cells in the presence index.
    Indexed = 0,
    /// Test every other person, including those in distant places.
    Exhaustive = 1,
}

/// One confirmed spoken act. Changing the projection never replays the turn.
#[derive(Clone, Copy)]
pub struct Turn<'a> {
    /// Original record for the authorized presenter.
    pub speech: Speech,
    /// Global IDs in the scene's local slot order.
    pub cast: &'a [u32],
    /// Per-scene key for the fragment decisions.
    pub seed: u64,
    /// Source of candidates for the acoustic test.
    pub search: Search,
    /// Witnesses per output page, from one through 32.
    pub page_size: u32,
}

/// GPU counters for this snapshot and volume. The owner can compare the
/// neighborhood sum with all ordered pairs without replaying any utterances.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Statistics {
    /// Occupied spatial cells. Zero in an exhaustive scan.
    pub cells: u32,
    /// Non-cast pages in the output.
    pub pages: u32,
    /// Candidates examined for this speaker, excluding the speaker.
    pub examined: u32,
    /// Listeners who heard directly or received a fragment.
    pub confirmed: u32,
    /// Sum of the candidate counts with each person as a possible speaker.
    pub neighborhoods: u32,
    /// Number of ordered pairs of distinct people.
    pub pairs: u32,
}

/// Private receipt for a fragment test, whether or not it succeeded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Draw {
    /// Number of Philox blocks used including the accepted one.
    pub attempts: u32,
    /// Accepted word before reduction to basis points.
    pub word: u32,
}

struct Record {
    person: u32,
    target: bool,
    hearing: Hearing,
    draw: Option<Draw>,
}

/// Private world record. Never hand this whole value to a witness.
pub struct Audience {
    speech: Speech,
    cast: usize,
    records: Vec<Record>,
    stats: Statistics,
}

impl std::fmt::Debug for Audience {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Audience").finish_non_exhaustive()
    }
}

impl Audience {
    /// One original act, independent of page count.
    #[must_use]
    pub fn speech(&self) -> Speech {
        self.speech
    }

    /// Map a scene slot to its original global ID.
    #[must_use]
    pub fn person(&self, slot: u8) -> Option<u32> {
        self.records[..self.cast]
            .get(slot as usize)
            .map(|record| record.person)
    }

    /// Whether this person was explicitly targeted. A group has no explicit targets.
    #[must_use]
    pub fn target(&self, person: u32) -> Option<bool> {
        self.record(person).map(|record| record.target)
    }

    /// Acoustic channel only, before social interpretation. Unknown IDs have no view.
    #[must_use]
    pub fn witness(&self, person: u32) -> Option<Hearing> {
        self.record(person).map(|record| record.hearing)
    }

    /// Private replay receipt. Do not forward this to an observer.
    #[must_use]
    pub fn draw(&self, person: u32) -> Option<Draw> {
        self.record(person)?.draw
    }

    /// Private counts for the owner of this projection.
    #[must_use]
    pub fn statistics(&self) -> Statistics {
        self.stats
    }

    fn record(&self, person: u32) -> Option<&Record> {
        self.records.iter().find(|row| row.person == person)
    }
}

fn parameters(scene: Acoustics<'_>, turn: Turn<'_>) -> [u32; 10] {
    let speech = turn.speech;
    [
        speech.fact,
        speech.tick,
        u32::from(speech.author),
        speech.targets.map_or(u32::MAX, u32::from),
        speech.volume as u32,
        scene.noise,
        turn.seed as u32,
        (turn.seed >> 32) as u32,
        turn.search as u32,
        turn.page_size,
    ]
}

fn request(scene: Acoustics<'_>, turn: Turn<'_>) -> Result<Vec<u32>, Error> {
    let sites = scene.map.places();
    let sizes = [
        sites.len(),
        turn.cast.len(),
        scene.people.len(),
        scene.barriers.len(),
    ];
    let speech = turn.speech;
    if sizes.iter().any(|&size| size > 1517)
        || speech.intensity > 10_000
        || speech.act as u32 > Act::Farewell as u32
    {
        return Err(Error::Shape);
    }
    if 14 + sizes[0] + sizes[1] + 4 * sizes[2] + 3 * sizes[3] > 1517 {
        return Err(Error::Shape);
    }
    let mut words = parameters(scene, turn).to_vec();
    words.extend(sizes.map(|size| size as u32));
    words.extend_from_slice(sites);
    words.extend_from_slice(turn.cast);
    for person in scene.people {
        words.extend([
            person.person,
            person.place,
            person.position,
            u32::from(person.attentive),
        ]);
    }
    for barrier in scene.barriers {
        words.extend([barrier.place, barrier.position, barrier.kind as u32]);
    }
    Ok(words)
}

type Checked<T> = Result<T, SocietyError>;

fn header(words: &[u32; 12], turn: Turn<'_>, n: usize) -> Checked<Statistics> {
    let speaker = *turn.cast.get(turn.speech.author as usize).ok_or(Reply)?;
    let cast = turn.cast.len();
    if n > 100 || n < cast || cast > 8 || !(1..=32).contains(&turn.page_size) {
        return Err(Reply);
    }
    let binding = [
        turn.speech.fact,
        turn.speech.tick,
        speaker,
        n as u32,
        cast as u32,
    ];
    if words[..5] != binding || words[11] != turn.search as u32 {
        return Err(Reply);
    }
    let stats = Statistics {
        pages: words[5],
        cells: words[6],
        examined: words[7],
        confirmed: words[8],
        neighborhoods: words[9],
        pairs: words[10],
    };
    if stats.pages != ((n - cast) as u32).div_ceil(turn.page_size) {
        return Err(Reply);
    }
    validate(stats, turn.search, n as u32)?;
    Ok(stats)
}

fn validate(stats: Statistics, mode: Search, n: u32) -> Checked<()> {
    if stats.confirmed > stats.examined
        || stats.examined >= n
        || stats.examined > stats.neighborhoods
        || stats.neighborhoods > stats.pairs
        || stats.pairs != n * (n - 1)
    {
        return Err(Reply);
    }
    match mode {
        Search::Indexed if (1..=n).contains(&stats.cells) => Ok(()),
        Search::Exhaustive
            if stats.cells == 0
                && stats.examined == n - 1
                && stats.neighborhoods == stats.pairs =>
        {
            Ok(())
        }
        _ => Err(Reply),
    }
}

fn take<'a>(tail: &mut &'a [u32], n: usize) -> Checked<&'a [u32]> {
    tail.split_off(..n).ok_or(Reply)
}

fn index(tail: &mut &[u32], people: &[Presence], cells: u32) -> Checked<Vec<u32>> {
    let order = take(tail, people.len())?;
    for (i, &slot) in order.iter().enumerate() {
        if slot as usize >= people.len() || order[..i].contains(&slot) {
            return Err(Reply);
        }
    }
    let ids: Vec<_> = order
        .iter()
        .map(|&index| people[index as usize].person)
        .collect();
    if cells == 0 && !ids.is_sorted() {
        return Err(Reply);
    }
    let mut prefix = 0;
    let mut last = None;
    for _ in 0..cells {
        let range = take(tail, 4)?;
        let key = (range[0], range[1]);
        if range[2] as usize != prefix || range[3] == 0 || last.is_some_and(|prev| prev >= key) {
            return Err(Reply);
        }
        let end = prefix.checked_add(range[3] as usize).ok_or(Reply)?;
        check_cell(order.get(prefix..end).ok_or(Reply)?, people, key)?;
        prefix = end;
        last = Some(key);
    }
    if cells != 0 && prefix != people.len() {
        return Err(Reply);
    }
    Ok(ids)
}

fn check_cell(slots: &[u32], people: &[Presence], key: (u32, u32)) -> Checked<()> {
    let mut last = None;
    for &slot in slots {
        let person = people[slot as usize];
        if (person.place, person.position / 8) != key
            || last.is_some_and(|prev| prev >= person.person)
        {
            return Err(Reply);
        }
        last = Some(person.person);
    }
    Ok(())
}

fn receipt(row: &[u32], speech: Speech) -> Checked<Record> {
    let (fact, tick) = (speech.fact, speech.tick);
    let hearing = match row[2] {
        0 => Hearing::Absent,
        1 => Hearing::Direct {
            fact,
            tick,
            tone: None,
        },
        2 => Hearing::Fragment { fact, tick },
        _ => return Err(Reply),
    };
    let draw = match (row[2], row[3], row[4]) {
        (0 | 1, 0, 0) => None,
        (0 | 2, attempts @ 1..=64, word @ 0..4_294_960_000) => Some(Draw { attempts, word }),
        _ => return Err(Reply),
    };
    Ok(Record {
        person: row[0],
        target: row[1] == 2,
        hearing,
        draw,
    })
}

fn participant(row: &[u32], slot: usize, turn: Turn<'_>) -> Checked<()> {
    let mask = turn.speech.targets.unwrap_or(0);
    let target = mask & (1 << slot) != 0;
    let speaker = slot == turn.speech.author as usize;
    if row[0] != turn.cast[slot] {
        return Err(Reply);
    }
    match (row[1], speaker, target) {
        (3, true, false) if row[2..] == [0, 0, 0] => Ok(()),
        (2, false, true) | (1, false, false) => Ok(()),
        _ => Err(Reply),
    }
}

fn page(tail: &mut &[u32], turn: Turn<'_>, i: usize, n: usize) -> Checked<()> {
    let cast = turn.cast.len();
    let size = turn.page_size as usize;
    if i >= cast && (i - cast).is_multiple_of(size) {
        let expected = (n - i).min(size);
        if take(tail, 1)?[0] as usize != expected {
            return Err(Reply);
        }
    }
    Ok(())
}

fn records(tail: &mut &[u32], ids: &[u32], turn: Turn<'_>) -> Checked<Vec<Record>> {
    let mut values = Vec::<Record>::with_capacity(ids.len());
    let mut next = 0;
    for i in 0..ids.len() {
        page(tail, turn, i, ids.len())?;
        let row = take(tail, 5)?;
        let rank = ids.iter().position(|&id| id == row[0]).ok_or(Reply)?;
        if i < turn.cast.len() {
            participant(row, i, turn)?;
        } else {
            if row[1] != 0 || rank < next {
                return Err(Reply);
            }
            next = rank + 1;
        }
        if values.iter().any(|r| r.person == row[0]) {
            return Err(Reply);
        }
        values.push(receipt(row, turn.speech)?);
    }
    Ok(values)
}

fn decode(words: &[u32], scene: Acoustics<'_>, turn: Turn<'_>) -> Checked<Audience> {
    let (head, mut tail) = words.split_first_chunk::<12>().ok_or(Reply)?;
    let stats = header(head, turn, scene.people.len())?;
    let ids = index(&mut tail, scene.people, stats.cells)?;
    let records = records(&mut tail, &ids, turn)?;
    let confirmed = records
        .iter()
        .filter(|r| r.hearing != Hearing::Absent)
        .count();
    if !tail.is_empty() || stats.confirmed as usize != confirmed {
        return Err(Reply);
    }
    Ok(Audience {
        speech: turn.speech,
        cast: turn.cast.len(),
        records,
        stats,
    })
}

impl LocalGpu {
    /// Project one already resolved speech onto an explicit acoustic snapshot.
    /// The cast has 1 to 8 people and the complete snapshot up to 100 people,
    /// 256 places and 128 barriers. No player or delivery model is required.
    ///
    /// # Errors
    /// An invalid shape, missing profile, device refusal or broken reply
    /// aborts the projection and never releases partial views.
    pub fn listeners(
        &self,
        scene: Acoustics<'_>,
        turn: Turn<'_>,
        block: u32,
    ) -> Result<Audience, SocietyError> {
        let input = request(scene, turn)?;
        let output = self.resolve(Program::Listeners, &input, block)?;
        decode(&output, scene, turn)
    }
}
