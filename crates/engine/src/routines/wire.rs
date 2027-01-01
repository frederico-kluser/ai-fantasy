//! Shape, references and identity echoes for the three FUT-04 requests.
use super::*;

pub(super) const REPLY: Error = Error::Device(SocietyError::Reply);
const NONE: u32 = u32::MAX;

pub(super) fn resolve(gpu: &LocalGpu, words: &[u32], block: u32) -> Result<Vec<u32>, Error> {
    gpu.resolve(Program::Routines, words, block)
        .map_err(Error::Device)
}

fn site(map: WorldMap<'_>, id: u32) -> Result<(), Error> {
    if id == NONE || !map.places().contains(&id) {
        return Err(Error::Format);
    }
    Ok(())
}

fn ties(words: &mut Vec<u32>, map: WorldMap<'_>, links: &[Tie]) -> Result<(), Error> {
    for link in links {
        site(map, link.place)?;
        let (tag, id) = match link.role {
            Role::Relative(person) => (1, person),
            Role::Signatory(account) => (2, account),
        };
        words.extend([tag, id, link.place, link.period.from, link.period.until]);
    }
    Ok(())
}

fn references(homes: &Households<'_>, profile: &Profile) -> Result<(), Error> {
    if profile.ties.len() > 8 {
        return Err(Error::Capacity);
    }
    let food = profile.station.food;
    if food.place != homes.occupation.supply.place || food.portions != homes.occupation.remaining {
        return Err(Error::Format);
    }
    site(homes.map, food.place)?;
    let start = profile.residence.from;
    if start < homes.horizon.from || profile.station.closed_at > u64::from(start) {
        return Err(Error::Format);
    }
    if let Some(sale) = profile.purchase
        && (sale.owner() != profile.worker.id
            || sale.bought_at() > u64::from(start)
            || sale.paid_at().is_some_and(|at| at > u64::from(start))
            || sale.consumed_at().is_some_and(|at| at > u64::from(start)))
    {
        return Err(Error::Format);
    }
    Ok(())
}

pub(super) fn register(homes: &Households<'_>, profile: &Profile) -> Result<Vec<u32>, Error> {
    references(homes, profile)?;
    let ranges = &homes.occupation.homes;
    let buildings = homes.map.buildings();
    let mut words = vec![
        0,
        profile.worker.id,
        profile.residence.from,
        profile.residence.until,
        profile.employment.from,
        profile.employment.until,
        profile.employer,
        profile.station.food.place,
        homes.map.scenario().population,
        ranges.len() as u32,
        buildings.len() as u32,
        profile.ties.len() as u32,
    ];
    for range in ranges {
        words.extend([range.building, range.first, range.count]);
    }
    for building in buildings {
        words.extend([building.id, building.place]);
    }
    ties(&mut words, homes.map, &profile.ties)?;
    Ok(words)
}

fn confirmed(homes: &Households<'_>, actor: u32, building: u32, home: u32) -> bool {
    let linked = homes
        .map
        .buildings()
        .iter()
        .any(|b| b.id == building && b.place == home);
    let occupied =
        homes.occupation.homes.iter().any(|r| {
            r.building == building && actor.checked_sub(r.first).is_some_and(|i| i < r.count)
        });
    linked && occupied
}

impl<'a> Routine<'a> {
    pub(super) fn registered(
        homes: &Households<'a>,
        profile: Profile,
        seed: u64,
        reply: &[u32],
    ) -> Result<Self, Error> {
        let &[actor, building, home, workplace] = reply else {
            return Err(REPLY);
        };
        if actor != profile.worker.id || workplace != profile.station.food.place || home == NONE {
            return Err(REPLY);
        }
        let map = homes.map;
        if !confirmed(homes, actor, building, home) {
            return Err(REPLY);
        }
        let clock = Clock {
            now: profile.residence.from.into(),
            seed,
            cursor: 0,
            events: vec![],
        };
        Ok(Self {
            map,
            profile,
            building,
            home,
            clock,
            visits: vec![],
        })
    }

    pub(super) fn termination(&self, at: u32) -> [u32; 5] {
        let job = self.profile.employment;
        [1, self.clock.now as u32, job.from, job.until, at]
    }

    pub(super) fn terminated(&self, clock: Clock, reply: &[u32]) -> Result<Self, Error> {
        let &[until] = reply else { return Err(REPLY) };
        if u64::from(until) != clock.now {
            return Err(REPLY);
        }
        let mut next = self.clone();
        next.profile.employment.until = until;
        next.clock = clock;
        Ok(next)
    }

    pub(super) fn admit(&self, day: Journey) -> Result<(), Error> {
        if self.visits.len() >= 64 {
            return Err(Error::Capacity);
        }
        site(self.map, day.square)?;
        if let Some(peer) = day.peer {
            site(self.map, peer.place)?;
            if peer.person == NONE {
                return Err(Error::Format);
            }
        }
        Ok(())
    }

    pub(super) fn travel(
        &self,
        gpu: &LocalGpu,
        day: Journey,
        block: u32,
    ) -> Result<[u32; 4], Error> {
        let workplace = self.profile.station.food.place;
        let trip = |src, dest, at| {
            let route = gpu
                .route(self.map, [src, dest], at, block)
                .map_err(Error::Map)?;
            u32::try_from(route.arrival).map_err(|_| Error::Capacity)
        };
        Ok([
            trip(self.home, workplace, day.leave.into())?,
            trip(self.home, day.square, day.leave.into())?,
            trip(workplace, self.home, 0)?,
            trip(day.square, self.home, 0)?,
        ])
    }

    fn last_event(&self) -> u32 {
        self.visits
            .last()
            .map_or(0, |v| v.resolution.event.id as u32)
    }

    pub(super) fn request(&self, day: Journey, travel: [u32; 4]) -> [u32; 30] {
        let member = &self.profile;
        let shift = day.shift;
        let peer = day.peer.map_or([NONE, 0, 0, 0], |p| {
            [p.person, p.place, p.period.from, p.period.until]
        });
        let mut page = [0; 30];
        page[..10].copy_from_slice(&[
            2,
            self.clock.now as u32,
            self.last_event(),
            member.worker.id,
            member.residence.until,
            member.employment.from,
            member.employment.until,
            member.station.food.place,
            self.home,
            day.square,
        ]);
        page[10..21].copy_from_slice(&[
            self.clock.seed as u32,
            (self.clock.seed >> 32) as u32,
            day.event,
            day.leave,
            shift.window.from,
            shift.window.until,
            shift.seconds,
            shift.inputs,
            shift.wage_per_second,
            day.hunger,
            day.loneliness,
        ]);
        page[21..25].copy_from_slice(&travel);
        page[25..29].copy_from_slice(&peer);
        page[29] = self.map.scenario().population;
        page
    }
}

pub(super) struct Decision {
    offered: bool,
    purpose: Purpose,
    word: u32,
    stay: Presence,
    pub(super) home_at: u32,
    meeting: Option<Meeting>,
}

fn meeting(
    request: &[u32; 30],
    stay: Presence,
    person: u32,
    at: u32,
) -> Result<Option<Meeting>, Error> {
    if person == NONE && at == 0 {
        return Ok(None);
    }
    if person == NONE || person != request[25] || stay.place != request[26] {
        return Err(REPLY);
    }
    if !(stay.period.from..stay.period.until).contains(&at)
        || !(request[27]..request[28]).contains(&at)
    {
        return Err(REPLY);
    }
    Ok(Some(Meeting { person, at }))
}

fn activity(
    request: &[u32; 30],
    code: u32,
    offered: u32,
) -> Result<(Purpose, u32, u32, u32), Error> {
    Ok(match code {
        0 => (Purpose::Home, request[8], request[13], 0),
        1 if offered == 1 => (Purpose::Work, request[7], request[21], request[23]),
        2 => (Purpose::Search, request[9], request[22], request[24]),
        3 => (Purpose::Company, request[9], request[22], request[24]),
        _ => return Err(REPLY),
    })
}

impl Decision {
    pub(super) fn decode(request: &[u32; 30], reply: &[u32]) -> Result<Self, Error> {
        let [
            event,
            offered,
            code,
            word,
            place,
            from,
            until,
            home_at,
            peer,
            at,
        ] = <[u32; 10]>::try_from(reply).map_err(|_| REPLY)?;
        if event != request[12] || offered > 1 {
            return Err(REPLY);
        }
        let (purpose, site, arrive, back) = activity(request, code, offered)?;
        if place != site || from != arrive || from >= until {
            return Err(REPLY);
        }
        if from.checked_add(request[16]) != Some(until) || until.checked_add(back) != Some(home_at)
        {
            return Err(REPLY);
        }
        let stay = Presence {
            person: request[3],
            place,
            period: Period { from, until },
        };
        Ok(Self {
            offered: offered == 1,
            purpose,
            word,
            stay,
            home_at,
            meeting: meeting(request, stay, peer, at)?,
        })
    }

    pub(super) fn event(&self, request: &[u32; 30]) -> Event {
        let (phase, resource) = match self.purpose {
            Purpose::Work => (WORK_PHASE, self.stay.place),
            _ => (0, 0),
        };
        Event {
            id: request[12].into(),
            actor: self.stay.person,
            phase,
            resource,
            priority: 1,
            start: self.stay.period.from.into(),
            due: self.stay.period.until.into(),
        }
    }

    pub(super) fn visit(self, day: Journey, resolution: Resolution) -> Visit {
        Visit {
            offer: self.offered.then_some(day.shift),
            purpose: self.purpose,
            word: self.word,
            stay: self.stay,
            home_at: self.home_at,
            meeting: self.meeting,
            resolution,
            production: None,
        }
    }
}
