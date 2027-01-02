//! Transactional submission. A failed dispatch leaves the input cut intact.
use super::*;
use crate::{
    appraisal::Mind,
    goals::{Alternative, Evidence, Goal, Method, Outcome, Situation, View},
    pickup::{Action, Operation, Status},
    world_map::RouteError,
};
use wire::{Decision, Effect};

fn route_error(e: RouteError) -> SocietyError {
    match e {
        RouteError::Transport(e) => e.into(),
        RouteError::Refused(r) => SocietyError::Refused(r),
        RouteError::UnknownPlace(_) => Error::Shape.into(),
    }
}

pub(super) fn issue<'a>(
    gpu: &LocalGpu,
    o: Origin<'a>,
    block: u32,
) -> Checked<(Session<'a>, crate::world_map::Itinerary)> {
    let origin = storage::origin(o)?;
    let order = o.ledger.receipt(o.order).ok_or(Error::Shape)?;
    let grant = order.claim.and_then(|c| c.pending).ok_or(Error::Shape)?;
    let mut clock = o.clock.clone();
    clock.events.push(grant);
    let endpoints = [o.from, o.ledger.offer().place];
    let trip = gpu
        .route(o.map, endpoints, clock.now, block)
        .map_err(route_error)?;
    let frame = Frame::initial(o, &trip, order.actor, grant)?;
    frame.submit(gpu, &clock, wire::opening(o, grant)?, block)?;
    let tick = gpu.advance_pages(&clock, clock.now, &[], block)?.tick;
    let session = Session {
        map: o.map,
        origin,
        commands: vec![],
        frame,
        clock: tick.clock,
        next: tick.next,
        ledger: o.ledger.clone(),
        resolved: tick.resolved,
        receipt: None,
        review: None,
        resumed: None,
    };
    Ok((session, trip))
}

impl Session<'_> {
    pub(super) fn submit(&mut self, gpu: &LocalGpu, input: Command, block: u32) -> Checked<Reason> {
        let d = self.frame.submit(gpu, &self.clock, input, block)?;
        if d.frame == self.frame {
            return Ok(d.reason);
        }
        storage::reserve(self.commands.len(), d.effect)?;
        let mut candidate = self.clone();
        candidate.frame = d.frame;
        match d.effect {
            Effect::Still => {}
            Effect::Cut => {
                candidate.schedule(gpu, d.until, block)?;
                candidate.ledger = candidate.ledger.advance(gpu, d.until, &[], block)?;
            }
            Effect::Walk => candidate.arrive(gpu, d, block)?,
            Effect::Retry | Effect::Eat => candidate.finish(gpu, d, block)?,
            Effect::Collect | Effect::Replay => return Err(Reply),
        }
        candidate.commands.push(input);
        *self = candidate;
        Ok(d.reason)
    }

    fn schedule(&mut self, gpu: &LocalGpu, until: u32, block: u32) -> Checked<()> {
        let tick = gpu
            .advance_pages(&self.clock, until.into(), &[], block)?
            .tick;
        self.clock = tick.clock;
        self.next = tick.next;
        self.resolved.extend(tick.resolved);
        Ok(())
    }

    fn grant(&self, id: u64) -> Checked<Resolution> {
        self.resolved
            .iter()
            .find(|r| r.event.id == id)
            .copied()
            .ok_or(Reply)
    }

    fn post(
        &mut self,
        gpu: &LocalGpu,
        d: Decision,
        action: Action<'_>,
        block: u32,
    ) -> Checked<Posting> {
        let op = Operation {
            id: d.operation,
            actor: self.frame.actor(),
            revision: self.ledger.offer().revision,
            action,
        };
        self.ledger = self.ledger.advance(gpu, d.until, &[op], block)?;
        self.ledger.receipt(op.id).copied().ok_or(Reply)
    }

    fn arrive(&mut self, gpu: &LocalGpu, walk: Decision, block: u32) -> Checked<()> {
        self.clock.events.push(walk.event.ok_or(Reply)?);
        self.schedule(gpu, walk.until, block)?;
        let trip = self.grant(self.frame.key().id)?;
        let grant = self.grant(self.frame.local())?;
        let input = wire::grants(trip, grant)?;
        let d = self.frame.submit(gpu, &self.clock, input, block)?;
        self.frame = d.frame;
        let finding = self.frame.finding()?;
        let access = finding == Finding::Collected;
        let place = self.frame.place();
        let action = Action::Collect {
            order: self.frame.order(),
            grant,
            place,
            access,
        };
        let collection = self.post(gpu, d, action, block)?;
        let next = d.event.ok_or(Reply)?;
        match (access, collection.status) {
            (true, Status::Applied) => {}
            (false, Status::Obstructed) => self.review = Some(self.reconsider(gpu, next, block)?),
            _ => return Err(Reply),
        }
        self.clock.events.push(next);
        self.receipt = Some(Receipt {
            report: self.frame.accepted()?,
            revision: self.revision(),
            finding,
            place,
            collection,
            next,
        });
        Ok(())
    }

    fn situation(&self) -> Checked<Situation> {
        let a = self
            .ledger
            .balance(self.frame.actor())
            .ok_or(Reply)?
            .account;
        Ok(Situation {
            objective: self.frame.objective(),
            actor: a.actor,
            at: self.frame.at(),
            place: self.frame.place(),
            funds: a.cash,
            hunger: a.hunger,
        })
    }

    // The one known method is collecting the paid unit. No new purchase.
    fn unavailable(&self) -> Alternative {
        let offer = self.ledger.offer();
        Alternative {
            id: offer.id,
            revision: offer.revision,
            method: Method::Buy,
            place: offer.place,
            opens: offer.opens,
            closes: offer.closes,
            service: 1,
            price: 0,
            benefit: 1200,
            commitment: 0,
            effort: 0,
            risk: 0,
            known_method: true,
            known_means: true,
            access: false,
            reservation: None,
        }
    }

    fn reconsider(&self, gpu: &LocalGpu, next: Event, block: u32) -> Checked<Plan> {
        let s = self.situation()?;
        let reaction = Mind::new(s.actor, [0; 10]).advance(gpu, s.at, &[], block)?;
        let view = View {
            map: self.map,
            map_revision: 1,
            alternatives: &[self.unavailable()],
            reaction: &reaction,
            review_at: u32::try_from(next.due).map_err(|_| Reply)?,
        };
        let plan = Goal::new(s).plan(gpu, view, block)?;
        if plan.event() != next {
            return Err(Reply);
        }
        Ok(plan)
    }

    fn finish(&mut self, gpu: &LocalGpu, d: Decision, block: u32) -> Checked<()> {
        let next = self.receipt.ok_or(Reply)?.next;
        self.schedule(gpu, d.until, block)?;
        let grant = self.grant(next.id)?;
        if grant.event != next || !grant.granted {
            return Err(Reply);
        }
        let order = self.frame.order();
        let action = if d.effect == Effect::Retry {
            let plan = self.review.as_ref().ok_or(Reply)?;
            let evidence = Evidence {
                map: self.map,
                observed: None,
                interrupted: false,
                funds: self.situation()?.funds,
            };
            let outcome = plan.execute(gpu, grant, evidence, block)?;
            let Outcome::Replan(goal) = outcome else {
                return Err(Reply);
            };
            self.resumed = Some(goal);
            Action::Retry(order)
        } else {
            Action::Eat(order)
        };
        if self.post(gpu, d, action, block)?.status != Status::Applied {
            return Err(Reply);
        }
        Ok(())
    }
}
