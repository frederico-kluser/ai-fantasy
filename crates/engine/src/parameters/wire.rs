//! Fixed HCS1 layouts. Only table lookups, transport and reply validation.
use super::*;

impl<T> From<[T; 8]> for Values<T> {
    fn from(words: [T; 8]) -> Self {
        let [
            portions,
            materials,
            cash,
            seconds_per_portion,
            inputs_per_portion,
            wage_per_second,
            vacancies,
            tools,
        ] = words;
        Self {
            portions,
            materials,
            cash,
            seconds_per_portion,
            inputs_per_portion,
            wage_per_second,
            vacancies,
            tools,
        }
    }
}

impl Values {
    pub(super) fn words(self) -> [u32; 8] {
        [
            self.portions,
            self.materials,
            self.cash,
            self.seconds_per_portion,
            self.inputs_per_portion,
            self.wage_per_second,
            self.vacancies,
            self.tools,
        ]
    }
}

impl Catalog {
    pub(super) fn decode(words: &[u32]) -> Result<Self> {
        let Some((bounds, fixed)) = words.split_first_chunk::<16>() else {
            return Err(BAD);
        };
        let &[
            people,
            window,
            hunger_per_hour,
            wear_per_hour,
            threshold,
            meal_seconds,
            repair_seconds,
            relief,
        ] = fixed
        else {
            return Err(BAD);
        };
        if fixed.contains(&0)
            || bounds
                .as_chunks::<2>()
                .0
                .iter()
                .any(|pair| pair[0] > pair[1])
        {
            return Err(BAD);
        }
        let limits = std::array::from_fn(|i| bounds[2 * i]..=bounds[2 * i + 1]);
        Ok(Self {
            limits: Values::from(limits),
            people,
            window,
            hunger_per_hour,
            wear_per_hour,
            threshold,
            meal_seconds,
            repair_seconds,
            relief,
        })
    }
}

impl Forecast {
    // The device computes all three ceilings. The reported output must attain
    // one of them without violating another, and the billed units must balance.
    fn verify(self) -> Result<Self> {
        let ceilings = [self.by_time, self.by_material, self.by_cash];
        let billed = self
            .potential
            .checked_mul(self.values.seconds_per_portion)
            .and_then(|seconds| seconds.checked_mul(self.values.wage_per_second));
        if !ceilings.contains(&self.potential)
            || ceilings.iter().any(|&n| n < self.potential)
            || self.payroll > self.values.cash
            || billed != Some(self.payroll)
        {
            return Err(BAD);
        }
        Ok(self)
    }
}

impl Design {
    pub(super) fn request(self, village: &AuthoredVillage<'_>) -> Result<(Vec<u32>, u32)> {
        let premise = village
            .layout()
            .premises
            .iter()
            .find(|p| p.id == self.workshop)
            .ok_or(Error::UnknownBuilding(self.workshop))?;
        let scenario = village.map().scenario();
        let mut words = vec![
            1,
            scenario.population,
            scenario.crisis.into(),
            (premise.usage == Use::Workshop).into(),
            premise.capacity.ok_or(BAD)?,
            premise.place,
        ];
        match self.settings {
            Settings::Assisted(food, pace) => words.extend([0, food as u32, pace as u32]),
            Settings::Explicit(values) => {
                words.push(1);
                words.extend(values.words());
            }
        }
        Ok((words, premise.place))
    }

    pub(super) fn decode(self, reply: &[u32]) -> Result<Forecast> {
        let Some((&settings, &[by_time, by_material, by_cash, potential, payroll])) =
            reply.split_first_chunk::<8>()
        else {
            return Err(BAD);
        };
        let values = Values::from(settings);
        if let Settings::Explicit(input) = self.settings
            && input != values
        {
            return Err(BAD);
        }
        if !(1..=8).contains(&values.vacancies) || values.tools > 100 || settings[3..6].contains(&0)
        {
            return Err(BAD);
        }
        Forecast {
            values,
            by_time,
            by_material,
            by_cash,
            potential,
            payroll,
        }
        .verify()
    }

    pub(super) fn review(
        self,
        gpu: &LocalGpu,
        village: &AuthoredVillage<'_>,
        block: u32,
    ) -> Result<(Forecast, u32)> {
        let (words, place) = self.request(village)?;
        let reply = gpu.resolve(Program::Parameters, &words, block)?;
        Ok((self.decode(&reply)?, place))
    }
}
