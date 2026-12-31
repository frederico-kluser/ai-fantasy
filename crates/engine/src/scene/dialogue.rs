//! Detached records for two distinct consumers. The authorized presenter
//! reads [`Speech`] from a resolved render event. An individual observer
//! uses [`Observation::hearing`] on their own GPU-filtered perspective.
//! Never enrich a witness's view with the presenter's record.
//!
//! [`ApparentSignal`](super::ApparentSignal) names a permitted cue by its
//! catalog ID. Raw signal events also carry private causes and must stay
//! inside the trusted session.

use super::{
    Act, Axis, Check, Emotion, Event, EventKind, Failure, NONE, Object, Observation, Subject, Tag,
    Tone, Topic, Volume, wire::Reader,
};

/// A resolved spoken act for the presenter authorized to receive its content.
/// Scene IDs are local to this cast. The record retains no private memories,
/// deception flags, choice explanations or list of witnesses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Speech {
    /// Scene tick at which the utterance started.
    pub tick: u32,
    /// Local fact identifier.
    pub fact: u32,
    /// Speaker's cast index, from zero through seven.
    pub author: u8,
    /// Explicit target mask, zero for nobody in particular, None for the group.
    pub targets: Option<u8>,
    /// Spoken act selected by the engine.
    pub act: Act,
    /// Delivered tone. A listener may hear it differently.
    pub tone: Tone,
    /// Referenced subject. A named feeling does not attest to the speaker’s real emotion.
    pub topic: Topic,
    /// Magnitude in basis points from zero through 10,000.
    pub intensity: u32,
    /// Vocal volume.
    pub volume: Volume,
    /// What was requested or offered, where applicable.
    pub object: Option<Object>,
}

fn member(id: u32) -> Check<u8> {
    if id >= 8 {
        return Err(Failure::Format);
    }
    Ok(id as u8)
}

fn topic(kind: u32, id: u32) -> Check<Topic> {
    let subject = Subject::from_id(kind).ok_or(Failure::Format)?;
    if id == NONE {
        return (subject == Subject::SmallTalk)
            .then_some(Topic::SmallTalk)
            .ok_or(Failure::Format);
    }
    match subject {
        Subject::Person => Ok(Topic::Person(member(id)?)),
        Subject::Thing => Ok(Topic::Thing(id)),
        Subject::Place => Tag::from_id(id).map(Topic::Place).ok_or(Failure::Format),
        Subject::Event => Ok(Topic::Event(id)),
        Subject::Secret => Ok(Topic::Secret(id)),
        Subject::Rumor => Ok(Topic::Rumor(id)),
        Subject::Feeling => feeling(id),
        Subject::SmallTalk | Subject::None => Err(Failure::Format),
    }
}

fn feeling(id: u32) -> Check<Topic> {
    if let Some(emotion) = Emotion::from_id(id) {
        return Ok(Topic::Emotion(emotion));
    }
    let index = id.checked_sub(10).ok_or(Failure::Format)?;
    Axis::from_id(index).map(Topic::Axis).ok_or(Failure::Format)
}

fn object(act: Act, id: u32) -> Check<Option<Object>> {
    match act {
        Act::Request | Act::Offer => Object::from_id(id).map(Some).ok_or(Failure::Format),
        _ if id == NONE => Ok(None),
        _ => Err(Failure::Format),
    }
}

// Validate the render event’s audience and length-prefixed history.
// The caller receives no references to these words.
fn tables(mut r: Reader<'_>, author: u8) -> Check<()> {
    let listeners = r.table(2)?;
    if listeners.len() > 7 * 2 || r.table(4)?.len() > 12 * 4 {
        return Err(Failure::Format);
    }
    let mut seen = 1u8 << author;
    for &[id, channel] in listeners.as_chunks::<2>().0 {
        let mask = 1u8 << member(id)?;
        if channel > 2 || seen & mask != 0 {
            return Err(Failure::Format);
        }
        seen |= mask;
    }
    r.close()
}

fn tail(mut r: Reader<'_>, act: Act, author: u8) -> Check<Option<Object>> {
    let lie = r.word()?;
    let object = object(act, r.word()?)?;
    let destination = r.word()?;
    let blamed = r.word()?;
    let band = r.word()?;
    if lie > 1 || destination != NONE || (blamed != NONE && (lie == 0 || blamed >= 8)) {
        return Err(Failure::Format);
    }
    if band != NONE && band > 4 {
        return Err(Failure::Format);
    }
    tables(r, author)?;
    Ok(object)
}

impl TryFrom<Event<'_>> for Speech {
    type Error = Failure;

    /// Decode the GPU's render event without executing any dialogue rule.
    /// Returns [`Failure::Format`] for other event types or invalid fields.
    fn try_from(event: Event<'_>) -> Check<Self> {
        let mut r = Reader(event.fields);
        let fact = r.word()?;
        let author = member(r.word()?)?;
        let act = Act::from_id(r.word()?).ok_or(Failure::Format)?;
        let tone = Tone::from_id(r.word()?).ok_or(Failure::Format)?;
        let targets = match r.word()? {
            NONE => None,
            mask => Some(u8::try_from(mask).map_err(|_| Failure::Format)?),
        };
        let topic = topic(r.word()?, r.word()?)?;
        let intensity = r.word()?;
        let volume = Volume::from_id(r.word()?).ok_or(Failure::Format)?;
        if event.kind != EventKind::Render
            || fact == NONE
            || act as u32 > Act::Farewell as u32
            || intensity > 10_000
        {
            return Err(Failure::Format);
        }
        Ok(Self {
            tick: event.tick,
            fact,
            author,
            targets,
            act,
            tone,
            topic,
            intensity,
            volume,
            object: tail(r, act, author)?,
        })
    }
}

/// What a single authorized witness received. Only a direct observation
/// can carry a tone, and an absent observation carries no episode ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hearing {
    /// Heard directly.
    Direct {
        /// Local fact.
        fact: u32,
        /// Scene tick.
        tick: u32,
        /// Listener's interpretation when available.
        tone: Option<Tone>,
    },
    /// Partially heard.
    Fragment {
        /// Local fact.
        fact: u32,
        /// Scene tick.
        tick: u32,
    },
    /// Saw the event without hearing it.
    Seen {
        /// Local fact.
        fact: u32,
        /// Scene tick.
        tick: u32,
    },
    /// Learned of the event through a report.
    Told {
        /// Local fact.
        fact: u32,
        /// Scene tick.
        tick: u32,
    },
    /// No episode was perceived.
    Absent,
}

impl Observation {
    /// Read just the channel and details provided to the witness by the GPU.
    ///
    /// # Errors
    /// Returns [`Failure::Format`] for an invalid channel, fact or tone placement.
    pub fn hearing(&self) -> Check<Hearing> {
        let Some(view) = &self.perceived else {
            return Ok(Hearing::Absent);
        };
        let (fact, tick, tone) = (view.fact, view.tick, view.tone);
        if fact == NONE {
            return Err(Failure::Format);
        }
        match (view.channel, tone) {
            (0, _) => Ok(Hearing::Direct { fact, tick, tone }),
            (1, None) => Ok(Hearing::Fragment { fact, tick }),
            (2, None) => Ok(Hearing::Seen { fact, tick }),
            (3, None) => Ok(Hearing::Told { fact, tick }),
            _ => Err(Failure::Format),
        }
    }
}
