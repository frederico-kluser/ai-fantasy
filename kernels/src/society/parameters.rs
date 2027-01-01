//! CAL-01. Reference settings, one serial food station and two competing needs.
use crate::{
    Check, Fault, Page,
    draws::{Key, philox},
    require,
};

const PEOPLE: u32 = 100;
const HOUR: u32 = 3600;
const HUNGER: u32 = 250;
const WEAR: u32 = 2000;
const THRESHOLD: u32 = 1000;
const MEAL: u32 = 60;
const REPAIR: u32 = 300;
const RELIEF: u32 = 1200;
const FULL: u32 = 10000 * HOUR;

const FOOD: [u32; 2] = [0, 300];
const MATERIAL: [u32; 2] = [0, 4096];
const CASH: [u32; 2] = [0, 1_000_000];
const CYCLE: [u32; 2] = [60, HOUR];
const COST: [u32; 2] = [1, 16];
const WAGE: [u32; 2] = [1, 8];
const SLOTS: [u32; 2] = [1, 8];
const TOOLS: [u32; 2] = [0, PEOPLE];

fn catalog(p: &mut Page) -> Check {
    p.emit(FOOD)?;
    p.emit(MATERIAL)?;
    p.emit(CASH)?;
    p.emit(CYCLE)?;
    p.emit(COST)?;
    p.emit(WAGE)?;
    p.emit(SLOTS)?;
    p.emit(TOOLS)?;
    p.emit([PEOPLE, HOUR, HUNGER, WEAR, THRESHOLD, MEAL, REPAIR, RELIEF])
}

fn checked(n: u32, [low, high]: [u32; 2]) -> Check<u32> {
    require(n >= low && n <= high, Fault::Range)?;
    Ok(n)
}

fn settings(p: &mut Page) -> Check {
    require(p.len() >= 7, Fault::Invalid)?;
    require(p.get(1) == PEOPLE && p.get(2) <= 1, Fault::Range)?;
    require(p.get(3) == 1 && p.get(4) > 0, Fault::Denied)?;
    // A zero resource cannot serialize a station on the event clock.
    require(p.get(5) != 0, Fault::Conflict)?;
    match p.get(6) {
        0 if p.len() == 9 => {
            require(p.get(7) <= 1 && p.get(8) <= 1, Fault::Unknown)?;
            let food = if p.get(7) == 0 { 120 } else { 60 };
            let cycle = if p.get(8) == 0 { 600 } else { 300 };
            p.emit([food, 48, 28800, cycle, 2, 1, 4, 20])
        }
        1 if p.len() == 15 => {
            for i in 7..15 {
                p.put(p.get(i))?;
            }
            Ok(())
        }
        _ => Err(Fault::Invalid),
    }
}

// Forecast only. No resident is employed and no stock or cash is moved.
fn assess(p: &mut Page) -> Check {
    settings(p)?;
    let stock = checked(p.output(0), FOOD)?;
    let inputs = checked(p.output(1), MATERIAL)?;
    let cash = checked(p.output(2), CASH)?;
    let seconds = checked(p.output(3), CYCLE)?;
    let cost = checked(p.output(4), COST)?;
    let wage = checked(p.output(5), WAGE)?;
    let slots = checked(p.output(6), SLOTS)?;
    checked(p.output(7), TOOLS)?;
    require((stock < PEOPLE) == (p.get(2) == 1), Fault::Conflict)?;
    let time = slots * (HOUR / seconds);
    let material = inputs / cost;
    let payroll = cash / (seconds * wage);
    let potential = time.min(material).min(payroll);
    p.emit([
        time,
        material,
        payroll,
        potential,
        potential * seconds * wage,
    ])
}

fn profile(p: &mut Page, i: u32, key: Key) -> Check {
    let actor = p.get(8 + i);
    for j in 0..i {
        require(p.get(8 + j) != actor, Fault::Duplicate)?;
    }
    let [a, b, c, d] = philox([0, actor, 18, 0], key);
    let owner = i >= p.get(4) && i < p.get(4) + p.get(7);
    let wear = if owner { c % 10001 } else { u32::MAX };
    p.emit([actor, a % 10001, b % 10001, wear, a, b, c, d])
}

// The supplied IDs are the verified settlement in founder-first order.
fn form(p: &mut Page) -> Check {
    require(p.len() == 8 + PEOPLE && p.get(3) == PEOPLE, Fault::Invalid)?;
    let founders = p.get(4);
    let slots = checked(p.get(6), SLOTS)?;
    let tools = checked(p.get(7), TOOLS)?;
    require(
        founders <= PEOPLE && tools <= PEOPLE - founders,
        Fault::Capacity,
    )?;
    let key = Key(p.get(1), p.get(2));
    for i in 0..PEOPLE {
        profile(p, i, key)?;
    }
    for i in 0..slots {
        p.emit([p.get(5), i, i * HOUR, (i + 1) * HOUR])?;
    }
    Ok(())
}

fn increase(p: &Page, i: u32, growth: u32) -> Check<u32> {
    let points = p.get(i);
    let remainder = p.get(i + 1);
    require(points <= 10000 && remainder < HOUR, Fault::Range)?;
    require(points != 10000 || remainder == 0, Fault::Range)?;
    Ok((points * HOUR + remainder + growth).min(FULL))
}

fn choose(hunger: u32, wear: u32, window: u32) -> (u32, u32) {
    let eat = window >= MEAL && hunger >= THRESHOLD * HOUR;
    let repair = window >= REPAIR && wear >= THRESHOLD * HOUR;
    if eat && (!repair || hunger >= wear) {
        (1, MEAL)
    } else if repair {
        (2, REPAIR)
    } else {
        (0, 0)
    }
}

fn preview(p: &mut Page) -> Check {
    require(p.len() == 9, Fault::Invalid)?;
    let elapsed = p.get(5);
    let used = p.get(6);
    let window = p.get(7);
    require(
        elapsed <= 86400 && used <= elapsed && window <= HOUR,
        Fault::Time,
    )?;
    let mut hunger = increase(p, 1, elapsed * HUNGER)?;
    let mut wear = increase(p, 3, used * WEAR)?;
    let (choice, duration) = choose(hunger, wear, window);
    match p.get(8) {
        0..=3 => {}
        4 if choice == 1 => hunger = hunger.saturating_sub(RELIEF * HOUR),
        5 if choice == 2 => wear = 0,
        4 | 5 => return Err(Fault::Conflict),
        _ => return Err(Fault::Unknown),
    }
    p.emit([
        choice,
        duration,
        hunger / HOUR,
        hunger % HOUR,
        wear / HOUR,
        wear % HOUR,
    ])
}

/// Resolve one authoring request. The four operations are independent rows.
pub fn run(p: &mut Page) -> Check {
    require(p.len() > 0, Fault::Invalid)?;
    match p.get(0) {
        0 if p.len() == 1 => catalog(p),
        1 => assess(p),
        2 => form(p),
        3 => preview(p),
        _ => Err(Fault::Unknown),
    }
}
