//! Initial holdings for the regular reference profile only. Every owner has
//! one portion already allocated. The full market must round-trip unchanged.
use super::*;

impl Market {
    pub(crate) fn restored(schedule: Schedule) -> Self {
        let mut books: Vec<_> = schedule
            .profiles
            .iter()
            .map(|profile| Book {
                actor: profile.actor,
                food: 1,
                wear: profile.tool,
                mean: 700,
                debt: None,
                rights: 0,
                custody: None,
            })
            .collect();
        books.sort_by_key(|b| b.actor);
        Self {
            chain: schedule.clock().seed,
            recipe: crate::shifts::origin::SETTINGS,
            services: vec![],
            schedule,
            books,
        }
    }
}
