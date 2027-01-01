//! HCF1's fixed crisis inputs and submission order. A rule failure discards
//! the caller's candidate frame. Only the device resolves each operation.
use super::{ChronicleError, DAY, DayLog, Frame};
use crate::{
    LocalGpu,
    clock::{Clock, Event, Resolution, Tick},
    encounter::{Encounter, Meeting, Participant},
    planning::{MealContext, MealPlan},
    production::{Shift, WORK_PHASE, Worker, Workshop},
    resident::{Activity, Perception, Resident, Traits},
    trade::{Order, Terms, Trade, sale_slot},
    world_map::{Building, FoodSupply, Route, Scenario, WorldMap},
};

const MARKET: u32 = 42;
const HOME: u32 = 77;
const SPEAK: u32 = 0;
const PEOPLE: u32 = 100;

pub(super) fn map() -> Result<WorldMap<'static>, ChronicleError> {
    const HOME_LOT: Building = Building {
        id: 1,
        place: HOME,
        capacity: PEOPLE,
    };
    const INBOUND: Route = Route {
        id: 1,
        from: MARKET,
        to: HOME,
        seconds: 30,
    };
    const RETURN: Route = Route {
        id: 2,
        from: HOME,
        to: MARKET,
        seconds: 30,
    };
    let scenario = Scenario {
        population: PEOPLE,
        crisis: true,
    };
    Ok(WorldMap::import(
        &[MARKET, HOME],
        &[HOME_LOT],
        &[INBOUND, RETURN],
        scenario,
    )?)
}

fn request(id: u64, actor: u32, day: u64, slot: (u32, u32)) -> Event {
    Event {
        id,
        actor,
        phase: slot.0,
        resource: slot.1,
        priority: 1,
        start: day * DAY,
        due: day * DAY,
    }
}

pub(super) fn agenda(seed: u64) -> Clock {
    let shift = Event {
        start: 8 * DAY,
        ..request(9, 7, 9, (WORK_PHASE, MARKET))
    };
    let counter = sale_slot(MARKET);
    let talk = (SPEAK, 0);
    Clock {
        now: 0,
        seed,
        cursor: 0,
        events: vec![
            request(5, 17, 5, talk),
            shift,
            request(10, 7, 10, talk),
            request(11, 7, 10, counter),
            request(15, 7, 15, talk),
            request(20, 7, 20, counter),
            request(23, 18, 23, talk),
            request(31, 17, 31, talk),
        ],
    }
}

pub(super) fn found(gpu: &LocalGpu, block: u32) -> Result<Frame, ChronicleError> {
    let supply = FoodSupply {
        place: MARKET,
        portions: 1,
    };
    let occupation = gpu.occupy(map()?, supply, block)?;
    if !occupation.is_ready() {
        return Err(ChronicleError::Mismatch);
    }
    let workshop = Workshop {
        revision: 0,
        closed_at: 0,
        food: FoodSupply {
            portions: occupation.remaining,
            ..supply
        },
        inputs: 3,
        cash: 100_000,
    };
    let people = (0..occupation.scenario.population)
        .map(|id| Resident::new(id, 0, Traits::default()))
        .collect();
    Ok(Frame {
        occupation,
        people,
        workshop,
        worker: Worker { id: 7, cash: 10 },
        sale: None,
        question: None,
    })
}

struct Cut<'a> {
    gpu: &'a LocalGpu,
    block: u32,
    tick: &'a Tick,
}

impl Cut<'_> {
    fn confirmed(&self, id: u64) -> Result<Resolution, ChronicleError> {
        self.tick
            .resolved
            .iter()
            .find(|r| r.event.id == id && r.granted)
            .copied()
            .ok_or(ChronicleError::Mismatch)
    }

    fn advance(&self, frame: &mut Frame, copies: &[Perception]) -> Result<(), ChronicleError> {
        let clock = &self.tick.clock;
        let mut intervals: Vec<_> = frame
            .people
            .iter()
            .map(|p| p.during(Activity::Wait))
            .collect();
        // One paid day, from the previous confirmed cut through the end of day 9.
        if clock.now == 9 * DAY {
            intervals[7] = frame.people[7].during(Activity::Work);
        }
        frame.people = self
            .gpu
            .advance_residents(&intervals, clock, copies, self.block)?;
        Ok(())
    }

    fn work(&self, frame: &mut Frame) -> Result<(), ChronicleError> {
        let shift = Shift {
            revision: frame.workshop.revision,
            worker: frame.worker,
            work: self.confirmed(9)?,
            seconds_per_portion: DAY as u32,
            inputs_per_portion: 3,
            wage_per_second: 1,
        };
        let done = self
            .gpu
            .produce(frame.workshop, shift, self.tick.clock.now, self.block)?;
        frame.workshop = done.workshop;
        frame.worker = done.worker;
        Ok(())
    }

    fn buy(&self, frame: &mut Frame, plan: &MealPlan) -> Result<(), ChronicleError> {
        let order = Order {
            revision: frame.workshop.revision,
            buyer: frame.worker,
            plan,
            bid: self.confirmed(11)?,
            price: 100,
            terms: Terms::Credit { due: 12 * DAY },
        };
        let bought = self.gpu.buy(frame.workshop, order, self.block)?;
        let meal = self
            .gpu
            .consume(&bought.sale, &frame.people[7], self.block)?;
        frame.people[7] = meal.resident;
        frame.workshop = bought.workshop;
        frame.worker = bought.buyer;
        frame.sale = Some(meal.sale);
        Ok(())
    }

    fn pay(&self, frame: &mut Frame) -> Result<(), ChronicleError> {
        let prior = Trade {
            workshop: frame.workshop,
            buyer: frame.worker,
            sale: frame.sale.ok_or(ChronicleError::Mismatch)?,
        };
        let when = self.confirmed(20)?.event.due;
        let settled = self.gpu.repay(&prior, when, self.block)?;
        frame.workshop = settled.workshop;
        frame.worker = settled.buyer;
        frame.sale = Some(settled.sale);
        Ok(())
    }
}

impl Cut<'_> {
    fn plan(&self, frame: &Frame, id: usize, place: u32) -> Result<MealPlan, ChronicleError> {
        let context = MealContext {
            map: map()?,
            occupation: &frame.occupation,
            place,
        };
        Ok(self.gpu.plan_meal(&frame.people[id], context, self.block)?)
    }

    fn turn(
        &self,
        frame: &Frame,
        ids: [usize; 2],
        plans: &[MealPlan; 2],
        fact: u32,
    ) -> Result<Encounter, ChronicleError> {
        let meeting = Meeting {
            origin: 0,
            fact,
            place: plans[0].place(),
            food: 3,
            speech_phase: SPEAK,
            interrupt_phase: 8,
        };
        let cast = [0, 1].map(|slot| Participant {
            person: &frame.people[ids[slot]],
            plan: &plans[slot],
            position: slot as u32,
        });
        Ok(self.gpu.encounter(self.tick, meeting, &cast, self.block)?)
    }

    fn meeting(&self, frame: &mut Frame, day: u64) -> Result<DayLog, ChronicleError> {
        let (ids, place) = match day {
            5 | 23 => ([17, 18], HOME),
            10 | 15 => ([7, 8], MARKET),
            _ => return Err(ChronicleError::Mismatch),
        };
        let plans = [
            self.plan(frame, ids[0], place)?,
            self.plan(frame, ids[1], place)?,
        ];
        let turn = self.turn(frame, ids, &plans, day as u32)?;
        let mut copies: Vec<_> = ids
            .into_iter()
            .filter_map(|id| turn.witness(id as u32)?.perception)
            .collect();
        let mut review = None;
        if day == 10 {
            self.buy(frame, &plans[0])?;
            frame.question = Some(turn.clone());
        }
        if day == 15 {
            let sale = frame.sale.as_ref().ok_or(ChronicleError::Mismatch)?;
            let ask = frame.question.as_ref().ok_or(ChronicleError::Mismatch)?;
            let reply = self.gpu.review_credit(sale, ask, &plans[1], self.block)?;
            copies.extend(reply.memory);
            review = Some(reply);
        }
        self.advance(frame, &copies)?;
        Ok(DayLog {
            talk: Some(turn),
            review,
        })
    }
}

pub(super) fn execute(
    gpu: &LocalGpu,
    block: u32,
    frame: &mut Frame,
    tick: &Tick,
) -> Result<DayLog, ChronicleError> {
    let cut = Cut { gpu, block, tick };
    let day = tick.clock.now / DAY;
    cut.advance(frame, &[])?;
    match day {
        5 | 10 | 15 | 23 => return cut.meeting(frame, day),
        9 => cut.work(frame)?,
        20 => cut.pay(frame)?,
        _ => {}
    }
    Ok(DayLog::default())
}
