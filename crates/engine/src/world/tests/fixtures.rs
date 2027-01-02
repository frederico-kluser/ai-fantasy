//! Separate host transport frames. No live device and no simulation.
use super::*;
use crate::{
    clock::{Clock, Event},
    pickup::Ledger,
    world_map::{Route, Scenario, WorldMap},
};

pub(super) const PAY: u32 = 1296400;

pub(super) fn unavailable() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/no-such-worker", root).unwrap()
}

pub(super) fn recorded(gpu: &LocalGpu) -> World<'_> {
    let lives = [
        PersonalHistory::recorded_visit(7),
        PersonalHistory::recorded_visit(9),
    ];
    let visit = Visit::recorded();
    let root = Root {
        profile: RULES,
        census: Census::recorded_visit(),
        market: visit.purchase().confirm(RULES, &visit.census).unwrap(),
        prices: Prices::recorded_visit().save(),
        lives: storage::histories(&lives).unwrap(),
    };
    World {
        gpu,
        block: 17,
        root: Arc::new(root),
        lives,
        scene: Session::recorded_open(gpu),
        steps: vec![],
        finished: None,
    }
}

pub(super) struct Visit {
    pub ledger: Ledger,
    pub clock: Clock,
    pub prices: Prices,
    pub census: Census,
}

impl Visit {
    pub fn recorded() -> Self {
        Self {
            ledger: Ledger::recorded_visit(),
            prices: Prices::recorded_visit(),
            census: Census::recorded_visit(),
            clock: Clock {
                now: PAY.into(),
                seed: 91,
                cursor: 2,
                events: vec![],
            },
        }
    }

    pub fn map(population: u32, crisis: bool) -> WorldMap<'static> {
        const ROADS: [Route; 2] = [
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
        WorldMap::import(&[3, 1], &[], &ROADS, Scenario { population, crisis }).unwrap()
    }

    fn origin(&self) -> Origin<'_> {
        let key = ActionKey {
            branch: 2,
            revision: 15400,
            id: 15408,
        };
        Origin {
            key,
            order: 15030,
            operation: 15040,
            objective: 15021,
            from: 3,
            map: Self::map(10, false),
            pass: None,
            control: Control::Delegated,
            ledger: &self.ledger,
            clock: &self.clock,
        }
    }

    pub fn purchase(&self) -> Purchase<'_> {
        let grant = |id, start, due| Resolution {
            event: Event {
                id,
                actor: 7,
                phase: 0,
                priority: 0,
                resource: 0,
                start,
                due,
            },
            draw: 7,
            granted: true,
        };
        let grants = [
            grant(15020, 1296326, 1296327),
            grant(15392, 1296392, 1296400),
        ];
        Purchase {
            market: self.census.market().unwrap(),
            records: vec![vec![1], vec![2], vec![3]],
            grants,
            origin: self.origin(),
            prices: &self.prices,
        }
    }
}

/// Reseal a deliberately damaged visit so the reader must check the inner records.
pub(super) fn rejected(changes: &[(usize, &[u8])]) -> Error {
    let gpu = unavailable();
    let original = recorded(&gpu).save().unwrap();
    let mut parts = wire::decode(RULES, &original).unwrap();
    for &(index, bytes) in changes {
        parts[index] = bytes;
    }
    let changed = wire::pack(RULES, &parts).unwrap();
    Archive::read(&gpu, RULES, changed.as_slice(), 17)
        .err()
        .unwrap()
}

pub(super) struct InterruptedStream;

impl io::Read for InterruptedStream {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::ConnectionReset.into())
    }
}
