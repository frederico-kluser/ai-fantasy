//! Private meal choices. Only a confirmed arrival can reveal the locked door.
use crate::rules::{Call, Check, Fault, List, require};

#[inline(always)]
fn pair(low: u32, high: u32) -> u64 {
    low as u64 | ((high as u64) << 32)
}

// Locate a founder in MAP-03's compact allocation. The first residents in
// each range hold the portions actually assigned to that home.
#[inline(always)]
fn residence(c: &mut Call) -> Check {
    let actor = c.next()?;
    let population = c.next()?;
    let homes = c.table(5)?;
    require(homes.n <= 16, Fault::Capacity)?;
    require(actor < population, Fault::Missing)?;
    let mut next = 0u32;
    for i in 0..homes.n {
        let id = homes.at(i, 0);
        let count = homes.at(i, 3);
        let portions = homes.at(i, 4);
        require(i == 0 || homes.at(i - 1, 0) < id, Fault::Invalid)?;
        require(homes.at(i, 2) == next, Fault::Invalid)?;
        require(count > 0 && portions <= count, Fault::Range)?;
        let end = next.checked_add(count).ok_or(Fault::Range)?;
        if actor >= next && actor < end {
            let held = (actor - next < portions) as u32;
            c.emit([0, actor, id, homes.at(i, 1), held])?;
        }
        next = end;
    }
    require(next == population, Fault::Invalid)
}

struct Person {
    actor: u32,
    now: u64,
    hunger: u32,
    remainder: u32,
    sociability: i32,
    fear: u32,
}

impl Person {
    #[inline(always)]
    fn read(c: &mut Call) -> Check<Self> {
        let actor = c.next()?;
        let now = pair(c.next()?, c.next()?);
        let hunger = c.range(0, 10000)?;
        let remainder = c.range(0, 3599)?;
        let sociability = c.next()? as i32;
        require(sociability.unsigned_abs() <= 10000, Fault::Range)?;
        require(hunger < 10000 || remainder == 0, Fault::Range)?;
        let fear = c.range(0, 10000)?;
        Ok(Self {
            actor,
            now,
            hunger,
            remainder,
            sociability,
            fear,
        })
    }
}

struct Home {
    current: u32,
    building: u32,
    place: u32,
    portion: u32,
    arrival: u64,
    blocked: bool,
}

impl Home {
    #[inline(always)]
    fn read(c: &mut Call, person: &Person, mode: u32) -> Check<Self> {
        let from = c.next()?;
        let building = c.next()?;
        let place = c.next()?;
        let portion = c.range(0, 1)?;
        let arrival = pair(c.next()?, c.next()?);
        let owner = c.next()?;
        let prior = c.next()?;
        if mode != 1 {
            require(mode != 5 || from != place, Fault::Conflict)?;
            require(owner == person.actor, Fault::Denied)?;
            require(
                prior == 1 + (from == place) as u32 && portion == 1,
                Fault::Conflict,
            )?;
            require(arrival == person.now, Fault::Time)?;
        } else {
            require(owner == 0 && prior == 0, Fault::Invalid)?;
            require(arrival >= person.now, Fault::Time)?;
            require((from == place) == (arrival == person.now), Fault::Time)?;
        }
        let current = if mode == 2 { place } else { from };
        Ok(Self {
            current,
            building,
            place,
            portion,
            arrival,
            blocked: mode != 1,
        })
    }
}

#[inline(always)]
fn received(list: List, i: u32) -> u64 {
    pair(list.at(i, 6), list.at(i, 7))
}

#[inline(always)]
fn impression(memories: List, i: u32, actor: u32) -> Check<(u32, u32, u32, u32)> {
    let known = memories.at(i, 1);
    let source = memories.at(i, 2);
    let signal = memories.at(i, 3);
    let weight = memories.at(i, 4);
    let fidelity = memories.at(i, 5);
    require(memories.at(i, 0) == actor, Fault::Denied)?;
    require(known == 1 || (known == 0 && source == 0), Fault::Invalid)?;
    require(
        signal < 12 && weight <= 10000 && fidelity <= 10000,
        Fault::Range,
    )?;
    let strength = weight * fidelity / 10000;
    Ok((known, source, signal, strength))
}

// Consider the most recent recognized gain. A later threat or offense
// from that contact withdraws the opportunity. No omniscient stock lookup.
#[inline(always)]
fn contact(person: &Person, memories: List) -> Check<Option<(u32, i32)>> {
    require(memories.n <= 8, Fault::Capacity)?;
    let mut candidate = None;
    let mut previous = 0;
    for i in 0..memories.n {
        let at = received(memories, i);
        require(at >= previous && at <= person.now, Fault::Time)?;
        previous = at;
        let (known, source, signal, strength) = impression(memories, i, person.actor)?;
        if known == 0 || source == person.actor || strength == 0 {
            continue;
        }
        if signal == 9 {
            candidate = Some((source, strength as i32));
        } else if signal < 2 && candidate.is_some_and(|(actor, _)| actor == source) {
            candidate = None;
        }
    }
    Ok(candidate)
}

// Wait, walk home, request the home meal, ask a known contact, search locally.
#[inline(always)]
fn choose(person: &Person, home: &Home, aid: Option<(u32, i32)>) -> (u32, u32) {
    if person.hunger < 1000 {
        return (0, 0);
    }
    let available = !home.blocked && home.portion == 1;
    if available && home.current == home.place {
        return (2, 0);
    }
    if let Some((actor, strength)) = aid {
        let confidence = strength + person.sociability - person.fear as i32;
        let cost = (home.arrival - person.now).min(10000) as i32;
        if confidence >= 0 && (!available || confidence + cost >= 7000) {
            return (3, actor);
        }
    }
    if available { (1, 0) } else { (4, 0) }
}

#[inline(always)]
pub(super) fn decide(c: &mut Call) -> Check {
    let mode = c.range(0, 5)?;
    if mode == 3 || mode == 4 {
        return super::walk::apply(c, mode);
    }
    if mode == 0 {
        return residence(c);
    }
    let person = Person::read(c)?;
    let home = Home::read(c, &person, mode)?;
    let aid = contact(&person, c.table(8)?)?;
    let (intent, target) = choose(&person, &home, aid);
    c.emit([
        mode,
        person.actor,
        person.now as u32,
        (person.now >> 32) as u32,
    ])?;
    c.emit([
        person.hunger,
        person.remainder,
        home.current,
        home.building,
        home.place,
        home.portion,
    ])?;
    c.emit([
        home.arrival as u32,
        (home.arrival >> 32) as u32,
        intent,
        target,
        (mode == 2) as u32,
    ])
}
