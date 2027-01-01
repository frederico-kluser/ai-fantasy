//! UNI-01. Reserve fixed occupants before opening beds and authorized plots.
//! Input tables follow the original order. Home IDs and plot IDs are disjoint.
use crate::{Check, Fault, Page, require};

const HEADER: u32 = 9;
const RESULT: u32 = 5;

struct Plan {
    people: u32,
    homes: u32,
    fixed: u32,
    posts: u32,
    house: u32,
    person: u32,
    job: u32,
}

fn plan(p: &Page) -> Check<Plan> {
    require(p.len() >= HEADER, Fault::Invalid)?;
    require(p.get(0) > 0 && p.get(1) <= 1, Fault::Range)?;
    require(p.get(3) < p.get(4), Fault::Missing)?;
    let (people, homes, fixed, posts) = (p.get(0), p.get(6), p.get(7), p.get(8));
    require(p.get(4) <= 16 && p.get(5) <= 32, Fault::Capacity)?;
    require(people <= 128 && fixed <= 128, Fault::Capacity)?;
    require(homes <= 32 && posts <= 32, Fault::Capacity)?;
    let house = HEADER + 2 * p.get(5);
    let person = house + 4 * homes;
    let job = person + 3 * fixed;
    require(job + 2 * posts == p.len(), Fault::Invalid)?;
    Ok(Plan {
        people,
        homes,
        fixed,
        posts,
        house,
        person,
        job,
    })
}

fn connections(p: &Page, a: &Plan) -> Check<u32> {
    let mut outward = 1_u32 << p.get(3);
    let mut back = outward;
    for _ in 0..p.get(4) {
        let mut edge = HEADER;
        while edge < a.house {
            let (from, to) = (p.get(edge), p.get(edge + 1));
            require(from < p.get(4) && to < p.get(4), Fault::Missing)?;
            if outward & (1 << from) != 0 {
                outward |= 1 << to;
            }
            if back & (1 << to) != 0 {
                back |= 1 << from;
            }
            edge += 2;
        }
    }
    Ok(outward & back)
}

fn existing(p: &Page, a: &Plan, id: u32, count: u32) -> bool {
    for i in 0..count {
        if p.get(a.person + 3 * i) == id {
            return true;
        }
    }
    false
}

fn references(p: &Page, a: &Plan) -> Check {
    for i in 0..a.fixed {
        let k = a.person + 3 * i;
        let slot = p.get(k + 1);
        require(slot < a.homes, Fault::Missing)?;
        require(p.get(a.house + 4 * slot) < 2, Fault::Invalid)?;
        require(!existing(p, a, p.get(k), i), Fault::Duplicate)?;
    }
    for i in 0..a.posts {
        let k = a.job + 2 * i;
        match p.get(k) {
            0 => require(p.get(k + 1) == 0, Fault::Invalid)?,
            1 => require(existing(p, a, p.get(k + 1), a.fixed), Fault::Missing)?,
            _ => return Err(Fault::Invalid),
        }
    }
    Ok(())
}

fn check_home(p: &Page, a: &Plan, i: u32) -> Check {
    let k = a.house + 4 * i;
    require(p.get(k) <= 2, Fault::Invalid)?;
    require(p.get(k + 2) < p.get(4), Fault::Missing)?;
    for j in 0..i {
        let other = a.house + 4 * j;
        let same = (p.get(k) == 2) == (p.get(other) == 2);
        require(!same || p.get(k + 1) != p.get(other + 1), Fault::Duplicate)?;
    }
    Ok(())
}

fn reserved(p: &Page, a: &Plan, house: u32) -> u32 {
    let mut count = 0;
    for i in 0..a.fixed {
        count += (p.get(a.person + 3 * i + 1) == house) as u32;
    }
    count
}

struct Beds {
    shortage: u32,
    disconnected: u32,
    vacancies: u32,
    reachable: u32,
}

fn count_beds(p: &Page, a: &Plan, access: u32) -> Check<Beds> {
    let mut beds = Beds {
        shortage: 0,
        disconnected: 0,
        vacancies: 0,
        reachable: 0,
    };
    for i in 0..a.homes {
        check_home(p, a, i)?;
        let k = a.house + 4 * i;
        let filled = reserved(p, a, i);
        let capacity = p.get(k + 3);
        beds.shortage += filled.saturating_sub(capacity);
        let free = if p.get(k) == 0 {
            0
        } else {
            capacity.saturating_sub(filled).min(a.people)
        };
        beds.vacancies += free;
        if access & (1 << p.get(k + 2)) == 0 {
            beds.disconnected += filled;
        } else {
            beds.reachable += free;
        }
    }
    Ok(beds)
}

fn diagnosis(p: &Page, a: &Plan, beds: Beds) -> (u32, u32) {
    if a.fixed > a.people {
        return (6, a.fixed - a.people);
    }
    let new = a.people - a.fixed;
    let shortage = beds.shortage + new.saturating_sub(beds.vacancies);
    if shortage != 0 {
        return (2, shortage);
    }
    let missing = beds.disconnected + new.saturating_sub(beds.reachable);
    if missing != 0 {
        return (3, missing);
    }
    match (p.get(1), p.get(2) < a.people) {
        (0, false) => (0, 0),
        (1, true) => (1, 0),
        (0, true) => (4, 0),
        _ => (5, 0),
    }
}

// Select in ascending (kind, source ID) order without reordering the map.
fn next_home(p: &Page, a: &Plan, access: u32, used: u32) -> Check<u32> {
    let mut best = a.homes;
    let mut kind = 3;
    let mut id = 0;
    for i in 0..a.homes {
        let k = a.house + 4 * i;
        if used & (1 << i) != 0 || p.get(k) == 0 {
            continue;
        }
        if access & (1 << p.get(k + 2)) == 0 {
            continue;
        }
        let candidate = p.get(k);
        if candidate < kind || candidate == kind && p.get(k + 1) < id {
            best = i;
            kind = candidate;
            id = p.get(k + 1);
        }
    }
    require(best < a.homes, Fault::Missing)?;
    Ok(best)
}

fn settle(p: &mut Page, a: &Plan, access: u32) -> Check {
    for i in 0..a.fixed {
        let k = a.person + 3 * i;
        p.emit([p.get(k), p.get(k + 1), p.get(k + 2), (i < p.get(2)) as u32])?;
    }
    let mut used = 0;
    let mut id = 0;
    let mut count = a.fixed;
    while count < a.people {
        let i = next_home(p, a, access, used)?;
        used |= 1 << i;
        let free = p.get(a.house + 4 * i + 3) - reserved(p, a, i);
        for _ in 0..free.min(a.people - count) {
            while existing(p, a, id, a.fixed) {
                id += 1;
            }
            p.emit([id, i, 0, (count < p.get(2)) as u32])?;
            count += 1;
            id += 1;
        }
    }
    Ok(())
}

fn positions(p: &mut Page, a: &Plan) -> Check {
    let mut next = a.fixed;
    for i in 0..a.posts {
        let k = a.job + 2 * i;
        if p.get(k) == 1 {
            p.emit([1, p.get(k + 1)])?;
        } else if next < a.people {
            p.emit([1, p.output(RESULT + 4 * next)])?;
            next += 1;
        } else {
            p.emit([0, 0])?;
        }
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    let a = plan(p)?;
    references(p, &a)?;
    let access = connections(p, &a)?;
    let (status, missing) = diagnosis(p, &a, count_beds(p, &a, access)?);
    let meals = p.get(2);
    let distributed = if status < 2 { meals.min(a.people) } else { 0 };
    p.emit([
        status,
        missing,
        distributed,
        meals - distributed,
        a.people.saturating_sub(meals),
    ])?;
    if status < 2 {
        settle(p, &a, access)?;
        positions(p, &a)?;
    }
    Ok(())
}
