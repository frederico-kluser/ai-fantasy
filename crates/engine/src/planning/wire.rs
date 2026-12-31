//! Structural checks for immutable home, perception and clock references.
use super::*;

fn combine(lo: u32, hi: u32) -> u64 {
    u64::from(lo) | (u64::from(hi) << 32)
}

fn balanced(o: &Occupation) -> bool {
    let crisis = matches!(o.readiness, crate::world_map::Readiness::Crisis);
    o.scenario.crisis == crisis
        && (o.shortage > 0) == crisis
        && o.distributed.checked_add(o.shortage) == Some(o.scenario.population)
        && o.distributed.checked_add(o.remaining) == Some(o.supply.portions)
        && (!crisis || o.remaining == 0)
}

impl MealContext<'_> {
    fn compatible(&self) -> bool {
        let o = self.occupation;
        let map = self.map;
        o.is_ready()
            && o.scenario == map.scenario()
            && balanced(o)
            && map.places().contains(&o.supply.place)
            && map.places().len() <= 16
            && map.routes().len() <= 32
            && map.buildings().len() <= 16
            && o.homes.len() <= map.buildings().len()
    }

    pub(super) fn homes(&self, actor: u32) -> Result<Call, RouteError> {
        if !self.compatible() {
            return Err(Error::Shape.into());
        }
        if !self.map.places().contains(&self.place) {
            return Err(RouteError::UnknownPlace(self.place));
        }
        let o = self.occupation;
        let mut words = vec![0, actor, o.scenario.population, o.homes.len() as u32];
        self.extend_homes(&mut words)?;
        Ok(Call::new(Rule::Planning, &words)?)
    }

    fn extend_homes(&self, words: &mut Vec<u32>) -> Result<(), Error> {
        let o = self.occupation;
        let mut total = 0u32;
        for (i, h) in o.homes.iter().enumerate() {
            let building = self
                .map
                .buildings()
                .iter()
                .find(|b| b.id == h.building && h.count <= b.capacity)
                .ok_or(Error::Shape)?;
            if i + 1 < o.homes.len() && h.count != building.capacity {
                return Err(Error::Shape);
            }
            if h.portions > 0 && h.first != total {
                return Err(Error::Shape);
            }
            total = total.checked_add(h.portions).ok_or(Error::Shape)?;
            words.extend([h.building, building.place, h.first, h.count, h.portions]);
        }
        if total != o.distributed {
            return Err(Error::Shape);
        }
        Ok(())
    }
}

impl Home {
    pub(super) fn read(words: &[u32]) -> Result<Self, Error> {
        let &[0, _, building, place, portion] = words else {
            return Err(Error::Reply);
        };
        Ok(Self {
            building,
            place,
            portion: portion == 1,
        })
    }

    pub(super) fn request(
        self,
        person: Snapshot<'_>,
        place: u32,
        due: u64,
        observation: Observation<'_>,
    ) -> Result<Call, Error> {
        let (mode, prior) = match observation {
            Observation::Initial => (1, None),
            Observation::Door(plan) => (2, Some(plan)),
            Observation::Road(plan) => (5, Some(plan)),
        };
        let mut words = vec![
            mode,
            person.actor,
            person.at as u32,
            (person.at >> 32) as u32,
            person.hunger.points,
            person.hunger.remainder,
            person.sociability as u32,
            person.fear,
            place,
            self.building,
            self.place,
            self.portion as u32,
            due as u32,
            (due >> 32) as u32,
            prior.map_or(0, MealPlan::actor),
            prior.map_or(0, |p| p.intent().tag()),
            person.memories.len() as u32,
        ];
        words.extend(person.memories.iter().flat_map(receipt));
        Call::new(Rule::Planning, &words)
    }
}

fn receipt(m: &Perception) -> [u32; 8] {
    [
        m.recipient,
        m.source.is_some() as u32,
        m.source.unwrap_or(0),
        m.signal as u32,
        m.importance,
        m.fidelity,
        m.at as u32,
        (m.at >> 32) as u32,
    ]
}

impl Intent {
    pub(crate) fn tag(self) -> u32 {
        match self {
            Self::Wait => 0,
            Self::WalkHome => 1,
            Self::EatAtHome => 2,
            Self::AskForFood { .. } => 3,
            Self::SeekFood => 4,
        }
    }

    fn read(tag: u32, target: u32) -> Option<Self> {
        Some(match (tag, target) {
            (0, 0) => Self::Wait,
            (1, 0) => Self::WalkHome,
            (2, 0) => Self::EatAtHome,
            (3, person) => Self::AskForFood { person },
            (4, 0) => Self::SeekFood,
            _ => return None,
        })
    }
}

impl MealPlan {
    // LocalGpu::evaluate has already checked the echo and all references.
    pub(super) fn read(words: &[u32], trip: Option<Itinerary>) -> Result<Self, Error> {
        let &[
            _,
            actor,
            lo,
            hi,
            points,
            remainder,
            place,
            building,
            destination,
            portion,
            _,
            _,
            tag,
            target,
            locked,
        ] = words
        else {
            return Err(Error::Reply);
        };
        let intent = Intent::read(tag, target).ok_or(Error::Reply)?;
        Ok(Self {
            actor,
            at: combine(lo, hi),
            hunger: Need { points, remainder },
            place,
            home: Home {
                building,
                place: destination,
                portion: portion == 1,
            },
            locked: locked == 1,
            intent,
            walk: trip.filter(|_| intent == Intent::WalkHome),
        })
    }
}

// Bind the returned home to the exact founder range in the occupation.
fn referenced(actor: u32, rows: &[u32], values: &[u32]) -> bool {
    let &[0, owner, id, site, portion] = values else {
        return false;
    };
    owner == actor
        && rows
            .as_chunks::<5>()
            .0
            .iter()
            .any(|&[house, place, first, count, stock]| {
                let Some(offset) = actor.checked_sub(first) else {
                    return false;
                };
                (id, site) == (house, place) && offset < count && portion == (offset < stock) as u32
            })
}

fn valid_intent(row: &[u32; 15], receipts: &[[u32; 8]]) -> bool {
    let Some(intent) = Intent::read(row[12], row[13]) else {
        return false;
    };
    let open = row[14] == 0 && row[9] == 1;
    match intent {
        Intent::WalkHome => open && row[6] != row[8],
        Intent::EatAtHome => open && row[6] == row[8],
        Intent::AskForFood { person } => {
            person != row[1]
                && receipts
                    .iter()
                    .any(|r| r[..4] == [row[1], 1, person, crate::resident::Signal::Gain as u32])
        }
        Intent::SeekFood | Intent::Wait => true,
    }
}

fn prior_matches(head: &[u32; 17], row: &[u32; 15]) -> bool {
    if head[0] == 1 {
        return head[14..16] == [0, 0] && row[6] == head[8] && row[14] == 0;
    }
    head[14] == head[1]
        && head[11] == 1
        && head[12..14] == head[2..4]
        && observation_matches(head, row)
}

fn observation_matches(head: &[u32; 17], row: &[u32; 15]) -> bool {
    let here = head[8] == head[10];
    match (head[0], head[15], here) {
        (2, 1, false) | (2, 2, true) => row[6] == head[10] && row[14] == 1,
        (5, 1, false) => row[6] == head[8] && row[14] == 0 && !matches!(row[12], 1 | 2),
        _ => false,
    }
}

fn echoed(head: &[u32; 17], reply: &[u32; 15]) -> bool {
    head[..6] == reply[..6]
        && head[9..14] == reply[7..12]
        && reply[9] <= 1
        && prior_matches(head, reply)
}

pub(crate) fn valid_reply(call: &Call, values: &[u32]) -> bool {
    let input = &call.fields[2..];
    match input {
        [0, actor, pop, n @ 1..=16, rows @ ..] => {
            actor < pop && rows.len() == *n as usize * 5 && referenced(*actor, rows, values)
        }
        [3 | 4, ..] => crate::walk::valid_reply(input, values),
        _ => meal_reply(input, values),
    }
}

fn meal_reply(input: &[u32], values: &[u32]) -> bool {
    let Some((head, rows)) = input.split_first_chunk::<17>() else {
        return false;
    };
    let Ok(reply) = <&[u32; 15]>::try_from(values) else {
        return false;
    };
    let receipts = rows.as_chunks::<8>().0;
    head[16] <= 8
        && rows.len() == head[16] as usize * 8
        && echoed(head, reply)
        && receipts.iter().all(|r| r[0] == head[1])
        && valid_intent(reply, receipts)
}
