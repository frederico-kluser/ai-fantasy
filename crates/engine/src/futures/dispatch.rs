//! Only frame construction, reference binding and complete publication.
use super::*;
use crate::world_map::{Building, FoodSupply, Route, RouteError, Scenario, WorldMap};

const HOMES: [Building; 1] = [Building {
    id: 1,
    place: 3,
    capacity: 300,
}];
const ROUTES: [Route; 2] = [
    Route {
        id: 1,
        from: 3,
        to: 1,
        seconds: 8,
    },
    Route {
        id: 2,
        from: 1,
        to: 3,
        seconds: 8,
    },
];

fn route_error(e: RouteError) -> SocietyError {
    match e {
        RouteError::UnknownPlace(_) => BAD,
        RouteError::Transport(e) => e.into(),
        RouteError::Refused(e) => SocietyError::Refused(e),
    }
}

pub(super) fn admit(gpu: &LocalGpu, r: Recipe, block: u32) -> Result<()> {
    if !(10..=300).contains(&r.population) {
        return Err(SocietyError::Refused(Refusal::Capacity));
    }
    let scenario = Scenario {
        population: r.population,
        crisis: false,
    };
    let map = WorldMap::import(&[3, 1], &HOMES, &ROUTES, scenario).map_err(|_| BAD)?;
    let food = FoodSupply {
        place: 1,
        portions: r.population,
    };
    let house = gpu.occupy(map, food, block).map_err(route_error)?;
    if !house.is_ready() || house.distributed != r.population {
        return Err(BAD);
    }
    for endpoints in [[3, 1], [1, 3]] {
        let trip = gpu.route(map, endpoints, 0, block).map_err(route_error)?;
        if trip.arrival != 8 {
            return Err(BAD);
        }
    }
    Ok(())
}

pub(super) fn choice(recipe: Recipe, policy: Policy, w: &[u32]) -> Result<Choice> {
    let &[kept, report, a, b, c, d] = w else {
        return Err(BAD);
    };
    if kept > 1 || report > 1 {
        return Err(BAD);
    }
    Ok(Choice {
        recipe,
        policy,
        kept: kept == 1,
        report: report == 1,
        draw: [a, b, c, d],
    })
}

impl Market {
    pub(super) fn words(self) -> [u32; 13] {
        let c = self.choice;
        let [a, b, d] = self.balances;
        [
            c.policy as u32,
            c.kept.into(),
            c.report.into(),
            a,
            b,
            d,
            self.debt,
            self.refused.into(),
            self.quote,
            self.judgment as u32,
            self.tone,
            self.listeners,
            self.wage,
        ]
    }
}

fn decode(w: &[u32], actor: u32, day: u32) -> Result<Day> {
    let row = Day(w.try_into().map_err(|_| BAD)?);
    if w[22] != (day + 1) * 86_400 + 322 {
        return Err(BAD);
    }
    if row.key() != (actor, day) || w[4] > 10000 || w[5] >= 3600 || w[11] > 10000 {
        return Err(BAD);
    }
    if w[9] > 2 || w[15] > 1 || w[16] > 1 || w[18] > 1 {
        return Err(BAD);
    }
    Ok(row)
}

fn append(rows: &mut Vec<Day>, words: &[u32], actor: u32, until: u32) -> Result<()> {
    let first = rows.len();
    if words.len() != (until as usize - first) * WORDS {
        return Err(BAD);
    }
    for chunk in words.as_chunks::<WORDS>().0 {
        let row = decode(chunk, actor, rows.len() as u32 + 1)?;
        if rows
            .last()
            .is_some_and(|last| last.cursor().2 != row.cursor().1)
        {
            return Err(BAD);
        }
        rows.push(row);
    }
    Ok(())
}

impl Census {
    pub(super) fn request(&self, actor: u32, until: u32) -> Vec<u32> {
        let r = self.recipe;
        let mut row = vec![
            1,
            r.seed,
            r.population,
            r.fair.into(),
            actor,
            self.through,
            until,
        ];
        row.extend(self.market.map_or([0; 13], Market::words));
        if let Some(previous) = self.day(actor, self.through) {
            row.extend(previous.0)
        }
        row
    }

    pub(super) fn publish(
        &self,
        mut batch: Vec<crate::society::Row>,
        until: u32,
        order: Order,
    ) -> Result<Self> {
        if batch.len() != self.rows.len() {
            return Err(BAD);
        }
        if order == Order::Reverse {
            batch.reverse()
        }
        let mut next = self.clone();
        for (id, (row, response)) in next.rows.iter_mut().zip(batch).enumerate() {
            let words = response.map_err(SocietyError::Refused)?;
            append(row, &words, id as u32, until)?;
        }
        next.through = until;
        Ok(next)
    }

    pub(super) fn submit(
        &self,
        gpu: &LocalGpu,
        until: u32,
        order: Order,
        block: u32,
    ) -> Result<Self> {
        if until <= self.through || until > 30 {
            return Err(SocietyError::Refused(Refusal::Time));
        }
        let mut input: Vec<_> = (0..self.recipe.population)
            .map(|a| self.request(a, until))
            .collect();
        if order == Order::Reverse {
            input.reverse()
        }
        let batch = gpu.society(Program::Futures, &input, block)?;
        self.publish(batch, until, order)
    }
}
