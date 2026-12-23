//! Data-only opening contract. IDs are the original order of the cast.
//! Numeric ranges, cycle checks and generation belong to the device.
use super::*;

/// Location, start time and optional controlled character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Venue {
    /// Social setting.
    pub place: Place,
    /// Layout selected independently of place.
    pub grid: Place,
    /// Starting weather.
    pub weather: Weather,
    /// Extra local association.
    pub natural: Option<Tag>,
    /// Minute of day.
    pub minute: u32,
    /// Optional player ID.
    pub player: Option<u8>,
    /// Whether an available player must supply their own action.
    pub manual: bool,
}
impl Venue {
    /// Use the default map for the place, with no assigned player.
    #[must_use]
    pub fn new(place: Place, weather: Weather, minute: u32) -> Self {
        Self {
            place,
            grid: place,
            weather,
            natural: None,
            minute,
            player: None,
            manual: true,
        }
    }
    pub(super) fn fields(self) -> [u32; 8] {
        [
            1,
            self.place as u32,
            self.grid as u32,
            self.weather as u32,
            self.natural.map_or(NONE, |t| t as u32),
            self.minute,
            optional(self.player),
            self.manual as u32,
        ]
    }
}

/// Exact values from a previous generation. Arrays follow catalog order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// Signed trait scores.
    pub traits: [i32; 10],
    /// Perceptiveness, eloquence and memory.
    pub aptitudes: [u32; 3],
    /// Weight per drive.
    pub weights: [u32; 15],
    /// Predrawn deficits at indices 2, 3, 4 and 8 through 13.
    pub deficits: [u32; 9],
    /// Up to three memories of a tag and its signed valence.
    pub associations: Vec<(Tag, i32)>,
}
impl Draft {
    fn write(&self, w: &mut Vec<u32>) -> Check<()> {
        let n = bound(self.associations.len(), 3)?;
        w.extend(self.traits.map(|v| v as u32));
        w.extend(self.aptitudes);
        w.extend(self.weights);
        w.extend(self.deficits);
        w.push(n);
        for &(tag, value) in &self.associations {
            w.extend([tag as u32, value as u32])
        }
        Ok(())
    }
}

/// One founder. Textual names remain with the consumer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// Profile from the historical catalog.
    pub archetype: Archetype,
    /// Starting condition.
    pub day: Day,
    /// Optional preferred drives, in order.
    pub preferred: [Option<Drive>; 2],
    /// Tag and positive attachment (true) or fear (false).
    pub association: Option<(Tag, bool)>,
    /// Fixed coordinates on the selected grid.
    pub position: Option<[u32; 2]>,
    /// Preserve this draft across generation attempts.
    pub locked: Option<Draft>,
}
impl Member {
    /// A rested member with values and position chosen on the GPU.
    #[must_use]
    pub fn new(archetype: Archetype) -> Self {
        Self {
            archetype,
            day: Day::Rested,
            preferred: [None; 2],
            association: None,
            position: None,
            locked: None,
        }
    }
    fn write(&self, w: &mut Vec<u32>) -> Check<()> {
        w.extend([self.archetype as u32, self.day as u32]);
        w.extend(self.preferred.map(|x| x.map_or(NONE, |d| d as u32)));
        w.extend(
            self.association
                .map_or([NONE, 0], |(t, a)| [t as u32, a as u32]),
        );
        w.extend(self.position.unwrap_or([NONE; 2]));
        w.push(self.locked.is_some() as u32);
        if let Some(ref draft) = self.locked {
            draft.write(w)?
        }
        Ok(())
    }
}

/// Relationship axis scores in each direction, A to B first.
pub type Axes = [[u32; 8]; 2];

/// An episode supplied to one pair's history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Episode {
    /// Historical event.
    pub event: Past,
    /// Character who acted.
    pub author: u8,
    /// Stored decision only for a locked relationship.
    pub secret: Option<bool>,
}

/// One explicitly chosen pair, in the orientation of the relationship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bond {
    /// Ordered character IDs.
    pub pair: [u8; 2],
    /// Archetype of this link.
    pub relation: Relation,
    /// History in generation order.
    pub events: Vec<Episode>,
    /// Fixed views of the relationship.
    pub locked: Option<Axes>,
}
impl Bond {
    /// A link with no supplied history or locked values.
    #[must_use]
    pub fn new(a: u8, b: u8, relation: Relation) -> Self {
        Self {
            pair: [a, b],
            relation,
            events: Vec::new(),
            locked: None,
        }
    }
    fn write(&self, w: &mut Vec<u32>) -> Check<()> {
        let n = bound(self.events.len(), 96)?;
        w.extend(self.pair.map(u32::from));
        w.extend([self.relation as u32, self.locked.is_some() as u32]);
        if let Some(values) = self.locked {
            w.extend(values.into_iter().flatten())
        }
        w.push(n);
        for event in &self.events {
            w.extend([
                event.event as u32,
                event.author.into(),
                event.secret.map_or(NONE, u32::from),
            ])
        }
        Ok(())
    }
}

/// Input to the complete opening transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    /// Cast and scene seeds, respectively.
    pub seeds: [u32; 2],
    /// Generation attempt.
    pub attempt: u32,
    /// Location and player control.
    pub venue: Venue,
    /// Up to eight characters.
    pub people: Vec<Member>,
    /// Up to 28 explicit relationships.
    pub bonds: Vec<Bond>,
    /// Fixed values for pairs deduced by the GPU.
    pub derived: Vec<([u8; 2], Axes)>,
}
impl Setup {
    /// Start from attempt zero and supply links as needed.
    #[must_use]
    pub fn new(seeds: [u32; 2], venue: Venue, people: Vec<Member>) -> Self {
        Self {
            seeds,
            venue,
            people,
            attempt: 0,
            bonds: Vec::new(),
            derived: Vec::new(),
        }
    }
    /// Pack an opening for Create, Prologue or Journal.
    ///
    /// # Errors
    /// Rejects section lengths beyond the binary layout.
    pub fn encode(&self) -> Check<Vec<u32>> {
        let mut w = self.seeds.to_vec();
        w.push(self.attempt);
        w.extend(self.venue.fields());
        w.push(bound(self.people.len(), 8)?);
        for member in &self.people {
            member.write(&mut w)?
        }
        w.push(bound(self.bonds.len(), 28)?);
        for bond in &self.bonds {
            bond.write(&mut w)?
        }
        w.push(bound(self.derived.len(), 28)?);
        for &(pair, axes) in &self.derived {
            w.extend(pair.map(u32::from));
            w.extend(axes.into_iter().flatten())
        }
        bound(w.len(), Mode::Cast.inputs() - 2)?;
        Ok(w)
    }
}
