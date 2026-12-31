//! One lane prepares an all-or-nothing occupation of immutable geography.
use super::geography;
use crate::rules::{Call, Check, Fault, List, require};

const BUILDINGS: u32 = 16;

// Reachability at preparation time. A later trip prices its own departure.
// Propagate both directions over the same immutable edges.
fn accessible(edges: List, sites: u32, source: u32) -> u32 {
    let mut outward = 1_u32 << source;
    let mut back = outward;
    for _ in 1..sites {
        for i in 0..edges.n {
            let from = 1_u32 << edges.at(i, 1);
            let to = 1_u32 << edges.at(i, 2);
            if outward & from != 0 {
                outward |= to;
            }
            if back & to != 0 {
                back |= from;
            }
        }
    }
    outward & back
}

struct Beds {
    physical_gap: u32,
    access_gap: u32,
    eligible: u32,
}

fn inspect(houses: List, sites: u32, connected: u32, population: u32) -> Check<Beds> {
    require(houses.n <= BUILDINGS, Fault::Capacity)?;
    let mut beds = Beds {
        physical_gap: population,
        access_gap: population,
        eligible: 0,
    };
    for i in 0..houses.n {
        let place = houses.at(i, 1);
        require(place < sites, Fault::Missing)?;
        for j in 0..i {
            require(houses.at(i, 0) != houses.at(j, 0), Fault::Duplicate)?;
        }
        // Subtract from demand so even 16 full-width capacities cannot wrap.
        let capacity = houses.at(i, 2);
        beds.physical_gap = beds.physical_gap.saturating_sub(capacity);
        if capacity > 0 && connected & (1_u32 << place) != 0 {
            beds.access_gap = beds.access_gap.saturating_sub(capacity);
            beds.eligible |= 1_u32 << i;
        }
    }
    Ok(beds)
}

// 0 ready, 1 requested food crisis, 2 insufficient housing, 3 no access,
// 4 unrequested shortage, 5 requested shortage absent.
fn diagnosis(beds: &Beds, crisis: u32, shortage: u32) -> (u32, u32) {
    if beds.physical_gap != 0 {
        return (2, beds.physical_gap);
    }
    if beds.access_gap != 0 {
        return (3, beds.access_gap);
    }
    if crisis != (shortage != 0) as u32 {
        return (4 + crisis, 0);
    }
    (crisis, 0)
}

fn first(houses: List, eligible: u32) -> u32 {
    let mut best = u32::MAX;
    let mut chosen = 0;
    for i in 0..houses.n {
        let id = houses.at(i, 0);
        if eligible & (1_u32 << i) != 0 && id <= best {
            best = id;
            chosen = i;
        }
    }
    chosen
}

fn allocate(
    c: &mut Call,
    houses: List,
    mut eligible: u32,
    population: u32,
    mut stock: u32,
) -> Check {
    let mut next = 0;
    let mut used = 0;
    for _ in 0..houses.n {
        if eligible == 0 || next == population {
            break;
        }
        let i = first(houses, eligible);
        eligible &= !(1_u32 << i);
        let count = houses.at(i, 2).min(population - next);
        let sent = stock.min(count);
        c.emit([houses.at(i, 0), next, count, sent])?;
        next += count;
        stock -= sent;
        used += 1;
    }
    require(next == population, Fault::Invalid)?;
    c.fill(10, used);
    Ok(())
}

pub(super) fn occupy(c: &mut Call) -> Check {
    let population = c.range(1, u32::MAX)?;
    let crisis = c.range(0, 1)?;
    let source = c.next()?;
    let stock = c.next()?;
    let sites = geography::sites(c)?;
    require(source < sites, Fault::Missing)?;
    let edges = c.table(5)?;
    geography::validate(edges, sites)?;
    let houses = c.table(3)?;
    let reach = accessible(edges, sites, source);
    let beds = inspect(houses, sites, reach, population)?;
    let shortage = population.saturating_sub(stock);
    let (status, missing) = diagnosis(&beds, crisis, shortage);
    let sent = if status < 2 { population.min(stock) } else { 0 };
    c.emit([2, population, crisis, source, stock])?;
    c.emit([status, missing, sent, stock - sent, shortage, 0])?;
    if status < 2 {
        allocate(c, houses, beds.eligible, population, sent)?;
    }
    Ok(())
}
