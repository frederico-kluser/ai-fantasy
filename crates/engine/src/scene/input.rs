//! Commands have no authority until accepted by the device.
use super::*;

/// Subject of an act. The referenced fact or person must be known to the actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    /// A character ID.
    Person(u8),
    /// A thing ID.
    Thing(u32),
    /// A place by tag.
    Place(Tag),
    /// A fact describing an event.
    Event(u32),
    /// A secret fact.
    Secret(u32),
    /// A reported fact.
    Rumor(u32),
    /// A feeling about oneself.
    Emotion(Emotion),
    /// A feeling about a relationship.
    Axis(Axis),
    /// No particular subject.
    SmallTalk,
    /// An act without a topic.
    None,
}
impl Topic {
    fn fields(self) -> [u32; 2] {
        let (kind, value) = match self {
            Self::Person(id) => (Subject::Person, id.into()),
            Self::Thing(id) => (Subject::Thing, id),
            Self::Place(tag) => (Subject::Place, tag as u32),
            Self::Event(id) => (Subject::Event, id),
            Self::Secret(id) => (Subject::Secret, id),
            Self::Rumor(id) => (Subject::Rumor, id),
            Self::Emotion(e) => (Subject::Feeling, e as u32),
            Self::Axis(a) => (Subject::Feeling, 10 + a as u32),
            Self::SmallTalk => (Subject::SmallTalk, NONE),
            Self::None => (Subject::None, NONE),
        };
        [kind as u32, value]
    }
}

/// A complete manual act. Omitted targets address the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Label {
    /// Act requested.
    pub act: Act,
    /// Speaker's intended tone.
    pub tone: Tone,
    /// Explicit target mask. Zero represents an empty list.
    pub targets: Option<u8>,
    /// Referent, when present.
    pub topic: Topic,
    /// Magnitude in basis points.
    pub intensity: u32,
    /// Loudness.
    pub volume: Volume,
    /// Whether the statement is deliberately false.
    pub is_false: bool,
    /// What is requested or offered.
    pub object: Option<Object>,
    /// Optional destination cell.
    pub destination: Option<u32>,
    /// Optional person blamed by the author.
    pub blamed: Option<u8>,
}
impl Label {
    /// Address the group at normal volume with intensity 5,000.
    #[must_use]
    pub fn new(act: Act, tone: Tone, topic: Topic) -> Self {
        Self {
            act,
            tone,
            targets: None,
            topic,
            intensity: 5000,
            volume: Volume::Normal,
            is_false: false,
            object: None,
            destination: None,
            blamed: None,
        }
    }
    fn write(self, w: &mut Vec<u32>) {
        w.extend([self.act as u32, self.tone as u32, optional(self.targets)]);
        w.extend(self.topic.fields());
        w.extend([
            self.intensity,
            self.volume as u32,
            u32::from(self.is_false),
            self.object.map_or(NONE, |v| v as u32),
            self.destination.unwrap_or(NONE),
            optional(self.blamed),
        ]);
    }
}

/// Address a particular draw without replacing its generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selector {
    /// Absolute draw sequence.
    Sequence(u32),
    /// Next draw matching the purpose and optional target.
    Purpose(Purpose, Option<u8>),
}
impl Selector {
    fn fields(self) -> [u32; 3] {
        match self {
            Self::Sequence(seq) => [0, seq, NONE],
            Self::Purpose(p, id) => [1, p as u32, optional(id)],
        }
    }
}

/// A single ordered request. Waiting may return without advancing time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// Let the scene handle the next opportunity.
    Wait,
    /// Change how the assigned player takes a turn.
    Control {
        /// Controlled ID.
        character: u8,
        /// Wait for a manual action.
        manual: bool,
    },
    /// Request a turn for the assigned player.
    TakeTurn(u8),
    /// Select most likely outcomes or resume normal sampling.
    MostLikely(bool),
    /// Queue an outcome for a specific draw.
    Force {
        /// Rule for matching a draw.
        selector: Selector,
        /// Requested outcome.
        outcome: u32,
    },
    /// Supply a manual action when requested.
    Say(Label),
}
impl Input {
    /// Arguments in the device's Begin format, excluding the length prefix.
    #[must_use]
    pub fn encode(self) -> Vec<u32> {
        match self {
            Self::Wait => vec![0],
            Self::Control { character, manual } => vec![1, character.into(), manual.into()],
            Self::TakeTurn(id) => vec![2, id.into()],
            Self::MostLikely(flag) => vec![3, flag.into()],
            Self::Force { selector, outcome } => {
                let [kind, id, target] = selector.fields();
                vec![4, kind, id, target, outcome]
            }
            Self::Say(label) => {
                let mut w = vec![5];
                label.write(&mut w);
                w
            }
        }
    }
}
