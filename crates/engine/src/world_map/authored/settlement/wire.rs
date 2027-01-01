use super::*;

pub(super) struct Address {
    pub home: Home,
    pub site: u32,
    pub open: bool,
    pub capacity: u32,
}

impl Address {
    fn kind(&self) -> u32 {
        match self.home {
            Home::Existing(_) => u32::from(self.open),
            Home::Plot(_) => 2,
        }
    }
}

impl AuthoredVillage<'_> {
    fn site(&self, id: u32) -> Checked<u32> {
        self.map()
            .slot(id)
            .map_err(|_| SettlementError::UnknownSupply(id))
    }

    pub(super) fn addresses(&self) -> Checked<Vec<Address>> {
        let homes = self.layout.premises.iter().filter_map(|house| {
            let Use::Home { fill } = house.usage else {
                return None;
            };
            Some((Home::Existing(house.id), house.place, fill, house.capacity))
        });
        let plots = self
            .layout
            .plots
            .iter()
            .map(|plot| (Home::Plot(plot.id), plot.place, true, plot.capacity));
        let mut result = Vec::new();
        for (home, place, open, beds) in homes.chain(plots) {
            if result.len() == 32 {
                return Err(SettlementError::Capacity);
            }
            result.push(Address {
                home,
                site: self.site(place)?,
                open,
                capacity: beds.ok_or(BAD)?,
            });
        }
        Ok(result)
    }

    fn header(&self, supply: FoodSupply) -> Checked<Vec<u32>> {
        let people = self.scenario.population;
        if !(1..=128).contains(&people)
            || self.initial.people.len() > 128
            || self.initial.posts.len() > 32
        {
            return Err(SettlementError::Capacity);
        }
        if self.places.len() > SITES as usize || self.layout.routes.len() > EDGES as usize {
            return Err(SettlementError::Capacity);
        }
        Ok(vec![
            people,
            u32::from(self.scenario.crisis),
            supply.portions,
            self.site(supply.place)?,
            self.places.len() as u32,
            self.layout.routes.len() as u32,
        ])
    }

    pub(in crate::world_map::authored) fn request(&self, supply: FoodSupply) -> Checked<Vec<u32>> {
        let mut words = self.header(supply)?;
        let addresses = self.addresses()?;
        let initial = self.initial;
        words.extend([
            addresses.len() as u32,
            initial.people.len() as u32,
            initial.posts.len() as u32,
        ]);
        for edge in self.layout.routes {
            words.extend([self.site(edge.from)?, self.site(edge.to)?]);
        }
        for address in &addresses {
            let (Home::Existing(id) | Home::Plot(id)) = address.home;
            words.extend([address.kind(), id, address.site, address.capacity]);
        }
        for person in initial.people {
            let index = addresses
                .iter()
                .position(|a| a.home == Home::Existing(person.home))
                .ok_or(BAD)?;
            words.extend([person.account.id, index as u32, person.account.cash]);
        }
        for post in initial.posts {
            words.extend([u32::from(post.holder.is_some()), post.holder.unwrap_or(0)]);
        }
        Ok(words)
    }
}
