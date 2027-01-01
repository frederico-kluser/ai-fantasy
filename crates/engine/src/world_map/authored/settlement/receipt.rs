//! Validate conservation and source references without recomputing paths or choosing homes.
use super::*;
use wire::Address;

fn check(ok: bool) -> Checked<()> {
    if ok { Ok(()) } else { Err(BAD) }
}

fn position(pair: [u32; 2]) -> Checked<Option<u32>> {
    match pair {
        [0, 0] => Ok(None),
        [1, id] => Ok(Some(id)),
        _ => Err(BAD),
    }
}

fn resident(row: [u32; 4], addresses: &mut [Address]) -> Checked<(Settler, bool)> {
    let [id, slot, cash, served] = row;
    check(served <= 1)?;
    let address = addresses.get_mut(slot as usize).ok_or(BAD)?;
    address.capacity = address.capacity.checked_sub(1).ok_or(BAD)?;
    Ok((
        Settler {
            account: Worker { id, cash },
            home: address.home,
            allocated: served == 1,
        },
        address.open,
    ))
}

impl<'a> AuthoredVillage<'a> {
    fn diagnosis(&self, tag: u32, missing: u32, shortage: u32) -> Checked<Readiness> {
        let population = self.scenario.population;
        let fixed = self.initial.people.len() as u32;
        if fixed > population {
            check(tag == 6 && missing == fixed - population)?;
            return Err(SettlementError::ExcessFounders(missing));
        }
        check(missing <= population)?;
        let readiness = Readiness::decode(tag, missing).ok_or(BAD)?;
        let requested = self.scenario.crisis;
        match readiness {
            Readiness::Ready => check(!requested && shortage == 0)?,
            Readiness::Crisis => check(requested && shortage > 0)?,
            Readiness::Food => check(!requested && shortage > 0)?,
            Readiness::NoCrisis => check(requested && shortage == 0)?,
            _ => (),
        }
        Ok(readiness)
    }

    fn residents(&self, rows: &[u32], distributed: u32) -> Checked<Vec<Settler>> {
        let mut addresses = self.addresses()?;
        let mut people: Vec<Settler> = Vec::new();
        let mut allocated = 0;
        for (index, &row) in rows.as_chunks::<4>().0.iter().enumerate() {
            let (person, open) = resident(row, &mut addresses)?;
            check(!people.iter().any(|p| p.account.id == person.account.id))?;
            if let Some(fixed) = self.initial.people.get(index) {
                check(
                    fixed.account == person.account && person.home == Home::Existing(fixed.home),
                )?;
            } else {
                check(open && person.account.cash == 0)?;
            }
            allocated += u32::from(person.allocated);
            people.push(person);
        }
        check(allocated == distributed)?;
        Ok(people)
    }

    fn appointments(&self, rows: &[u32], people: &[Settler]) -> Checked<Vec<Option<u32>>> {
        let mut holders = Vec::new();
        let recruits = people.get(self.initial.people.len()..).ok_or(BAD)?;
        let mut hired = 0;
        for (post, &row) in self.initial.posts.iter().zip(rows.as_chunks::<2>().0) {
            let holder = position(row)?;
            if post.holder.is_some() {
                check(holder == post.holder)?;
            } else if let Some(id) = holder {
                check(!holders.contains(&holder))?;
                check(recruits.iter().any(|person| person.account.id == id))?;
                hired += 1;
            } else {
                check(hired == recruits.len())?;
            }
            holders.push(holder);
        }
        Ok(holders)
    }

    pub(in crate::world_map::authored) fn settlement(
        &self,
        supply: FoodSupply,
        words: &[u32],
    ) -> Checked<Settlement<'a>> {
        let (&[tag, missing, distributed, remaining, shortage], rows) =
            words.split_first_chunk().ok_or(BAD)?;
        let population = self.scenario.population;
        check(distributed.checked_add(remaining) == Some(supply.portions))?;
        check(shortage == population.saturating_sub(supply.portions))?;
        if tag >= 2 {
            check(distributed == 0 && rows.is_empty())?;
        }
        let readiness = self.diagnosis(tag, missing, shortage)?;
        if tag >= 2 {
            return Err(SettlementError::Incompatible(readiness));
        }
        check(distributed == population - shortage)?;
        let residents = 4 * population as usize;
        check(rows.len() == residents + 2 * self.initial.posts.len())?;
        let (occupants, posts) = rows.split_at(residents);
        let people = self.residents(occupants, distributed)?;
        let holders = self.appointments(posts, &people)?;
        Ok(Settlement {
            initial: self.initial,
            readiness,
            distributed,
            remaining,
            shortage,
            people,
            holders,
        })
    }
}
