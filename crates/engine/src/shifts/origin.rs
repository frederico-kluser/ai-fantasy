//! Load the immutable first morning. The layout, roads and recipe belong to
//! this profile. All actual residents, addresses, skills and draws come from
//! the authenticated installation, never from a replacement formation.
use super::*;
use crate::{parameters::Aptitude, world::Error as Fault, world_map::FoodSupply};

#[cfg(test)]
mod tests;

pub(crate) type Row = [u32; 12];
type Read<T> = std::result::Result<T, Fault>;

pub(crate) const SETTINGS: Values = Values {
    portions: 100,
    materials: 4096,
    cash: 1_000_000,
    seconds_per_portion: 60,
    inputs_per_portion: 1,
    wage_per_second: 1,
    vacancies: 3,
    tools: 75,
};

fn roads() -> BTreeMap<u32, Path> {
    let leg = |out, back, edge| Path {
        out,
        back,
        outbound: vec![edge],
        returning: vec![edge + 1],
    };
    BTreeMap::from([
        (0, leg(180, 177, 1)),
        (1, leg(40, 51, 3)),
        (2, leg(240, 251, 5)),
    ])
}

fn station() -> Workshop {
    Workshop {
        revision: 0,
        closed_at: 0,
        food: FoodSupply {
            place: 42,
            portions: 0,
        },
        cash: SETTINGS.cash,
        inputs: SETTINGS.materials,
    }
}

fn slot(index: u32) -> Opening {
    Opening {
        building: 80,
        index,
        from: index * 3600,
        until: (index + 1) * 3600,
    }
}

fn row((person, aptitude): (&Resident, &Aptitude)) -> Read<Row> {
    let Home::Existing(home) = person.home else {
        return Err(Fault::Rules);
    };
    let [a, b, c, d] = aptitude.draw;
    Ok([
        person.account.id,
        home,
        person.account.cash,
        person.place,
        person.calendar.free.from,
        aptitude.food,
        aptitude.repair,
        aptitude.tool.map_or(u32::MAX, |n| n.points),
        a,
        b,
        c,
        d,
    ])
}

fn identity(index: usize, r: Row) -> Read<()> {
    let [id, home, cash, _, _, food, repair, wear, ..] = r;
    if food > 10000 || repair > 10000 {
        return Err(Fault::Format);
    }
    if index >= 25 {
        return if cash == 0 && wear <= 10000 {
            Ok(())
        } else {
            Err(Fault::Rules)
        };
    }
    let coins = if index.is_multiple_of(2) { 3 } else { 500 };
    if [id, home, cash, wear] != [index as u32, index as u32 + 1, coins, u32::MAX] {
        return Err(Fault::Rules);
    }
    Ok(())
}

fn decode(r: Row) -> Read<(Resident, Aptitude)> {
    let [id, home, cash, place, from, food, repair, wear, a, b, c, d] = r;
    let (site, time) = match home {
        1..=12 => (0, 0),
        13..=24 => (1, 3600),
        25 => (2, 0),
        _ => return Err(Fault::Format),
    };
    if site != place || from != if cash == 0 { time } else { 10800 } {
        return Err(Fault::Rules);
    }
    let calendar = Calendar {
        actor: id,
        free: Period { from, until: 86400 },
        hunger: Need::default(),
        debt: 0,
    };
    let person = Resident {
        account: Worker { id, cash },
        home: Home::Existing(home),
        place,
        skill: food,
        fixed: false,
        calendar,
    };
    let tool = (wear != u32::MAX).then_some(Need {
        points: wear,
        remainder: 0,
    });
    let profile = Aptitude {
        actor: id,
        food,
        repair,
        tool,
        draw: [a, b, c, d],
    };
    Ok((person, profile))
}

fn census(rows: &[Row]) -> Read<(Vec<Resident>, Vec<Aptitude>)> {
    let mut seen = std::collections::BTreeSet::new();
    let mut rooms = [2_u32; 25];
    rooms[24] = 52;
    let mut people = vec![];
    let mut profiles = vec![];
    for (index, &r) in rows.iter().enumerate() {
        identity(index, r)?;
        let (person, profile) = decode(r)?;
        if !seen.insert(profile.actor) {
            return Err(Fault::Format);
        }
        let room = &mut rooms[r[1] as usize - 1];
        *room = room.checked_sub(1).ok_or(Fault::Format)?;
        people.push(person);
        profiles.push(profile);
    }
    if rooms != [0; 25] {
        return Err(Fault::Format);
    }
    Ok((people, profiles))
}

impl Schedule {
    pub(crate) fn opening(&self) -> Read<Vec<Row>> {
        self.people.iter().zip(&self.profiles).map(row).collect()
    }

    pub(crate) fn restore(seed: u64, rows: &[Row]) -> Read<Self> {
        let (people, profiles) = census(rows)?;
        Ok(Self {
            clock: Clock {
                now: 0,
                seed,
                cursor: 0,
                events: vec![],
            },
            station: station(),
            values: SETTINGS,
            slots: (0..3).map(slot).collect(),
            roads: roads(),
            people,
            profiles,
            holder: None,
            history: vec![],
        })
    }
}
