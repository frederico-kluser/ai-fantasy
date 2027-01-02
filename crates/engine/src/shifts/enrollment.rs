//! Link immutable source tables by ID. Paths are resolved on the device.
use super::*;
use crate::world_map::RouteError;

fn reference(valid: bool) -> Result<()> {
    if valid { Ok(()) } else { Err(Error::Reference) }
}

fn home(village: &AuthoredVillage<'_>, home: Home) -> Result<u32> {
    let map = village.layout();
    match home {
        Home::Existing(id) => map
            .premises
            .iter()
            .find(|b| b.id == id && matches!(b.usage, Use::Home { .. }))
            .map(|b| b.place),
        Home::Plot(id) => map.plots.iter().find(|b| b.id == id).map(|b| b.place),
    }
    .ok_or(Error::Reference)
}

fn people(
    village: &AuthoredVillage<'_>,
    base: &Foundation<'_>,
    hours: &[Calendar],
) -> Result<Vec<Resident>> {
    let census = &base.settlement;
    reference(census.initial == village.initial() && village.map().scenario().population == 100)?;
    reference(census.people.len() == 100 && hours.len() == 100 && base.profiles.len() == 100)?;
    reference(census.holders.len() == census.initial.posts.len())?;
    let mut people = Vec::<Resident>::new();
    for &calendar in hours {
        let id = calendar.actor;
        reference(!people.iter().any(|p| p.account.id == id))?;
        let resident = census
            .people
            .iter()
            .find(|p| p.account.id == id)
            .ok_or(Error::Reference)?;
        let aptitude = base
            .profiles
            .iter()
            .find(|p| p.actor == id)
            .ok_or(Error::Reference)?;
        people.push(Resident {
            account: resident.account,
            home: resident.home,
            place: home(village, resident.home)?,
            skill: aptitude.food,
            fixed: census.holders.contains(&Some(id)),
            calendar,
        });
    }
    Ok(people)
}

fn slots(village: &AuthoredVillage<'_>, base: &Foundation<'_>) -> Result<Vec<Opening>> {
    let mut slots = base.openings.clone();
    let values = base.forecast.values;
    reference((1..=8).contains(&values.vacancies) && slots.len() == values.vacancies as usize)?;
    slots.sort_unstable_by_key(|s| s.index);
    let station = base.station;
    let building = slots[0].building;
    reference(
        village
            .layout()
            .premises
            .iter()
            .any(|b| b.id == building && b.place == station.food.place && b.usage == Use::Workshop),
    )?;
    reference(station.revision == 0 && station.closed_at == 0)?;
    reference(station.food.portions == base.settlement.remaining)?;
    reference(station.cash == values.cash && station.inputs == values.materials)?;
    for (i, slot) in slots.iter().enumerate() {
        reference(slot.building == building && slot.index as usize == i)?;
        reference(slot.from == i as u32 * 3600 && slot.until == slot.from + 3600)?;
    }
    Ok(slots)
}

fn path(
    gpu: &LocalGpu,
    village: &AuthoredVillage<'_>,
    from: u32,
    to: u32,
    block: u32,
) -> Result<Path> {
    let leg = |pair| {
        gpu.route(village.map(), pair, 0, block)
            .map_err(Error::Route)
    };
    let out = leg([from, to])?;
    let back = leg([to, from])?;
    let time =
        |n| u32::try_from(n).map_err(|_| Error::Route(RouteError::Refused(crate::Refusal::Range)));
    Ok(Path {
        out: time(out.arrival)?,
        back: time(back.arrival)?,
        outbound: out.routes,
        returning: back.routes,
    })
}

impl Schedule {
    /// Join the confirmed settlement, its original village and the coordinator's
    /// initial calendars. Cache both static directed paths for each home site.
    ///
    /// # Errors
    /// Rejects incompatible source tables, repeated or missing accounts,
    /// disconnected routes and costs that do not fit the schedule's time domain.
    pub fn open(
        gpu: &LocalGpu,
        village: &AuthoredVillage<'_>,
        base: &Foundation<'_>,
        hours: &[Calendar],
        block: u32,
    ) -> Result<Self> {
        let slots = slots(village, base)?;
        let people = people(village, base, hours)?;
        let mut roads = BTreeMap::new();
        for resident in &people {
            if let std::collections::btree_map::Entry::Vacant(entry) = roads.entry(resident.place) {
                entry.insert(path(
                    gpu,
                    village,
                    resident.place,
                    base.station.food.place,
                    block,
                )?);
            }
        }
        Ok(Self {
            clock: Clock {
                now: 0,
                seed: base.seed,
                cursor: 0,
                events: vec![],
            },
            station: base.station,
            values: base.forecast.values,
            slots,
            roads,
            people,
            profiles: base.profiles.clone(),
            holder: None,
            history: vec![],
        })
    }

    pub(super) fn slot(&self, offer: Offer) -> Result<Opening> {
        self.slots
            .get(offer.index as usize)
            .copied()
            .ok_or(Error::Reference)
    }

    fn append_people(&self, words: &mut Vec<u32>) -> Result<()> {
        for person in &self.people {
            let path = self.roads.get(&person.place).ok_or(Error::Reference)?;
            let calendar = person.calendar;
            words.extend([
                person.account.id,
                person.place,
                person.skill,
                calendar.free.from,
                calendar.free.until,
                calendar.hunger.points,
                calendar.hunger.remainder,
                path.out,
                path.back,
                person.account.cash,
                calendar.debt,
                person.fixed.into(),
            ]);
        }
        Ok(())
    }

    pub(super) fn request(&self, offer: Offer) -> Result<Vec<u32>> {
        let slot = self.slot(offer)?;
        let config = self.values;
        let mut words = vec![
            self.clock.now.try_into().map_err(|_| BAD)?,
            offer.day,
            slot.index,
            slot.from,
            slot.until,
            self.station.food.place,
            self.holder.is_some().into(),
            self.holder.unwrap_or(0),
            offer.release.into(),
            offer.available.into(),
            offer.access.into(),
            offer.minimum_skill,
            offer.call_after,
            config.seconds_per_portion,
            config.inputs_per_portion,
            config.wage_per_second,
            self.station.inputs,
            self.station.cash,
            self.people.len() as u32,
            slot.building,
        ];
        self.append_people(&mut words)?;
        Ok(words)
    }
}

fn imported(original: Resident, updates: &[Resident]) -> Result<Resident> {
    let id = original.account.id;
    let next = *updates
        .iter()
        .find(|p| p.account.id == id)
        .ok_or(Error::Reference)?;
    reference(next.calendar.actor == id && next.fixed == original.fixed)?;
    reference(next.place == original.place && next.home == original.home)?;
    reference(next.skill == original.skill)?;
    let deficit = next.calendar.hunger;
    reference(deficit.points <= 10000 && deficit.remainder < 3600)?;
    reference(deficit.points < 10000 || deficit.remainder == 0)?;
    reference(next.calendar.free.from <= next.calendar.free.until)?;
    Ok(next)
}

impl Schedule {
    /// Transfer an externally confirmed, quiescent cut from the same branch.
    /// The trusted coordinator supplies the current books and a complete census
    /// after trade, consumption or other activity. Keep the originating receipts
    /// separately. This checks identity and chronology, not the external actions.
    ///
    /// # Errors
    /// Rejects pending events, a different seed, rollback, a stale workshop
    /// revision, a changed address or skill, or a missing or duplicated account.
    pub fn resume(&self, clock: &Clock, station: Workshop, people: &[Resident]) -> Result<Self> {
        reference(clock.seed == self.clock.seed && clock.events.is_empty())?;
        reference(clock.now >= self.clock.now && u32::try_from(clock.now).is_ok())?;
        reference(clock.cursor >= self.clock.cursor)?;
        reference(station.food.place == self.station.food.place)?;
        reference(station.closed_at >= self.station.closed_at && station.closed_at <= clock.now)?;
        reference(station == self.station || station.revision > self.station.revision)?;
        reference(people.len() == self.people.len())?;
        let updated = self
            .people
            .iter()
            .map(|&actor| imported(actor, people))
            .collect::<Result<Vec<_>>>()?;
        let unchanged = station == self.station && updated == self.people;
        reference(unchanged || clock != &self.clock)?;
        Ok(Self {
            clock: clock.clone(),
            station,
            people: updated,
            ..self.clone()
        })
    }
}
