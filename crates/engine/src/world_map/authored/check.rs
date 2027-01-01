//! Temporary sparse ID indexes. No ordering here decides occupancy.
use super::*;

pub(super) fn project<'a, T, U>(
    rows: &'a [T],
    convert: impl Fn(&'a T) -> Result<U, VillageError>,
) -> Result<Vec<U>, VillageError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(rows.len())
        .map_err(|_| VillageError::Map(ImportError::Capacity))?;
    for row in rows {
        values.push(convert(row)?);
    }
    Ok(values)
}

pub(super) fn building(row: &Premise) -> Result<Building, VillageError> {
    Ok(Building {
        id: row.id,
        place: row.place,
        capacity: row
            .capacity
            .ok_or(VillageError::UnknownCapacity(Table::Building, row.id))?,
    })
}

struct Index<'a, T> {
    table: Table,
    entries: Vec<(u32, &'a T)>,
}

impl<'a, T> Index<'a, T> {
    fn new(table: Table, rows: &'a [T], id: fn(&T) -> u32) -> Result<Self, VillageError> {
        let mut entries = project(rows, |row| Ok((id(row), row)))?;
        entries.sort_unstable_by_key(|entry| entry.0);
        if let Some(pair) = entries.windows(2).find(|pair| pair[0].0 == pair[1].0) {
            return Err(VillageError::Duplicate(table, pair[0].0));
        }
        Ok(Self { table, entries })
    }

    fn find(&self, id: u32) -> Result<&'a T, VillageError> {
        self.entries
            .binary_search_by_key(&id, |entry| entry.0)
            .map(|slot| self.entries[slot].1)
            .map_err(|_| VillageError::Missing(self.table, id))
    }
}

fn plots(layout: Layout<'_>) -> Result<(), VillageError> {
    let places = Index::new(Table::Place, layout.sites, |site| site.id)?;
    Index::new(Table::Plot, layout.plots, |plot| plot.id)?;
    for plot in layout.plots {
        places.find(plot.place)?;
        plot.capacity
            .ok_or(VillageError::UnknownCapacity(Table::Plot, plot.id))?;
    }
    Ok(())
}

fn property(assets: &[Asset], people: &Index<Founder>) -> Result<(), VillageError> {
    let mut claims = project(assets, |asset| Ok((asset.id, asset.owner)))?;
    claims.sort_unstable();
    for pair in claims.windows(2) {
        let (id, owner) = pair[0];
        if pair[1].0 == id && pair[1].1 != owner {
            return Err(VillageError::OwnershipConflict(id));
        }
    }
    for pair in claims.windows(2) {
        if pair[0] == pair[1] {
            return Err(VillageError::Duplicate(Table::Asset, pair[0].0));
        }
    }
    for asset in assets {
        people.find(asset.owner)?;
    }
    Ok(())
}

fn assignments(
    initial: Initial<'_>,
    people: &Index<Founder>,
    buildings: &Index<Premise>,
) -> Result<(), VillageError> {
    Index::new(Table::Post, initial.posts, |post| post.id)?;
    for post in initial.posts {
        buildings.find(post.building)?;
        if let Some(id) = post.holder {
            people.find(id)?;
        }
    }
    for person in initial.people {
        let home = buildings.find(person.home)?;
        if !matches!(home.usage, Use::Home { .. }) {
            return Err(VillageError::NotHome(home.id));
        }
    }
    Ok(())
}

pub(super) fn references(layout: Layout<'_>, initial: Initial<'_>) -> Result<(), VillageError> {
    plots(layout)?;
    let people = Index::new(Table::Person, initial.people, |person| person.account.id)?;
    let buildings = Index::new(Table::Building, layout.premises, |building| building.id)?;
    Index::new(Table::Bond, initial.bonds, |bond| bond.id)?;
    for bond in initial.bonds {
        people.find(bond.from)?;
        people.find(bond.to)?;
    }
    property(initial.assets, &people)?;
    assignments(initial, &people, &buildings)
}
