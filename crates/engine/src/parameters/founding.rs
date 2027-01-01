//! Use exactly one confirmed authored settlement. No anonymous reallocation.
use super::*;

/// Starting abilities and optional issued tool, privately keyed by its owner.
/// Each issued tool is unique in the namespace of generated starter equipment.
/// Supplied property remains in [Settlement::initial].
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Aptitude {
    /// Original ID confirmed by the settlement.
    pub actor: u32,
    /// Food-production proficiency in points from zero to 10,000.
    pub food: u32,
    /// Repair proficiency on the same scale.
    pub repair: u32,
    /// Initial wear of this resident's issued tool, if any.
    pub tool: Option<Need>,
    /// Full device draw at counter [0, actor, 18, 0] for technical replay.
    pub draw: [u32; 4],
}

/// An unclaimed period at the serial station. No candidate or wage is assigned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Opening {
    /// Existing workshop building.
    pub building: u32,
    /// Station-local position, starting at zero.
    pub index: u32,
    /// First available second.
    pub from: u32,
    /// Exclusive deadline in seconds.
    pub until: u32,
}

/// Private starting state of the reference settlement. Keep the original
/// authored map for travel, its fixed posts and its relationships.
#[derive(Eq, PartialEq)]
pub struct Foundation<'a> {
    /// Original key for reproducing the profiles.
    pub seed: u64,
    /// Confirmed households, accounts, occupations and initial entitlements.
    pub settlement: Settlement<'a>,
    /// Starting books, after allocating the food entitlements once.
    pub station: Workshop,
    /// Accepted settings and theoretical ceilings.
    pub forecast: Forecast,
    /// One starting profile per resident in settlement order.
    pub profiles: Vec<Aptitude>,
    /// Work periods independent of the creator's fixed posts.
    pub openings: Vec<Opening>,
}

impl fmt::Debug for Foundation<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Foundation").finish_non_exhaustive()
    }
}

fn profile(record: [u32; 8], actor: u32) -> Result<Aptitude> {
    let [id, food, repair, wear, a, b, c, d] = record;
    if id != actor || food > 10000 || repair > 10000 {
        return Err(BAD);
    }
    let tool = match wear {
        u32::MAX => None,
        0..=10000 => Some(Need {
            points: wear,
            remainder: 0,
        }),
        _ => return Err(BAD),
    };
    Ok(Aptitude {
        actor,
        food,
        repair,
        tool,
        draw: [a, b, c, d],
    })
}

// Bind the returned owners to the authorized prefix of the already confirmed
// recruits. Neither the skill draws nor the wear values are regenerated here.
fn profiles(settlement: &Settlement<'_>, words: &[u32], count: u32) -> Result<Vec<Aptitude>> {
    let fixed = settlement.initial.people.len();
    let owners = settlement
        .people
        .get(fixed..)
        .and_then(|people| people.get(..count as usize))
        .ok_or(BAD)?;
    let profiles = settlement
        .people
        .iter()
        .zip(words.as_chunks::<8>().0)
        .map(|(person, &row)| profile(row, person.account.id))
        .collect::<Result<Vec<_>>>()?;
    let supplied = profiles
        .iter()
        .filter(|p| p.tool.is_some())
        .map(|p| p.actor);
    if !supplied.eq(owners.iter().map(|p| p.account.id)) {
        return Err(BAD);
    }
    Ok(profiles)
}

fn openings(words: &[u32], building: u32, count: u32) -> Result<Vec<Opening>> {
    if words.len() != 4 * count as usize {
        return Err(BAD);
    }
    let mut slots = Vec::new();
    let mut start = 0;
    for &[id, index, from, until] in words.as_chunks::<4>().0 {
        if id != building
            || index as usize != slots.len()
            || start != from
            || from.checked_add(3600) != Some(until)
        {
            return Err(BAD);
        }
        slots.push(Opening {
            building,
            index,
            from,
            until,
        });
        start = until;
    }
    Ok(slots)
}

impl Design {
    pub(super) fn members(self, people: &Settlement<'_>, settings: Values) -> Vec<u32> {
        let mut words = vec![
            2,
            self.seed as u32,
            (self.seed >> 32) as u32,
            people.people.len() as u32,
            people.initial.people.len() as u32,
            self.workshop,
            settings.vacancies,
            settings.tools,
        ];
        words.extend(people.people.iter().map(|p| p.account.id));
        words
    }

    pub(super) fn publish<'a>(
        self,
        settlement: Settlement<'a>,
        forecast: Forecast,
        place: u32,
        reply: &[u32],
    ) -> Result<Foundation<'a>> {
        let (records, rest) = reply
            .split_at_checked(settlement.people.len() * 8)
            .ok_or(BAD)?;
        let values = forecast.values;
        let openings = openings(rest, self.workshop, values.vacancies)?;
        let profiles = profiles(&settlement, records, values.tools)?;
        let station = Workshop {
            revision: 0,
            closed_at: 0,
            food: FoodSupply {
                place,
                portions: settlement.remaining,
            },
            inputs: values.materials,
            cash: values.cash,
        };
        Ok(Foundation {
            seed: self.seed,
            settlement,
            station,
            forecast,
            profiles,
            openings,
        })
    }

    /// Validate the design, populate authorized homes and generate private
    /// starting profiles. No earlier settlement is changed on any failure.
    ///
    /// # Errors
    /// Propagates assessment and population failures. Rejects excess tools,
    /// missing or swapped profiles, invalid offers and failed submissions.
    pub fn form<'a>(
        self,
        gpu: &LocalGpu,
        village: &AuthoredVillage<'a>,
        block: u32,
    ) -> Result<Foundation<'a>> {
        let (forecast, place) = self.review(gpu, village, block)?;
        let supply = FoodSupply {
            place,
            portions: forecast.values.portions,
        };
        let people = village
            .populate(gpu, supply, block)
            .map_err(Error::Settlement)?;
        let input = self.members(&people, forecast.values);
        let reply = gpu.resolve(Program::Parameters, &input, block)?;
        self.publish(people, forecast, place, &reply)
    }
}
