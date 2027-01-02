//! The service schedule must match the actual FUT-07 plan, FUT-08 claim and
//! shared agenda. None of these tentative roots escapes before the return.
use super::*;
use crate::{
    appraisal::Mind,
    clock::{Event, Resolution},
    goals::{
        Alternative, Evidence, Goal, Method, Observed, Outcome, Permit, Plan, Situation, Stage,
    },
    pickup::{Action, Operation, Stage as State, Status},
    trade::Terms,
    world_map::WorldMap,
};

const DENIED: SocietyError = SocietyError::Refused(Refusal::Denied);

pub(super) struct Run<'a> {
    pub gpu: &'a LocalGpu,
    pub block: u32,
    pub map: WorldMap<'a>,
}

impl Visit<'_> {
    fn offer(self) -> Alternative {
        let o = self.ledger.offer();
        Alternative {
            id: o.id,
            revision: o.revision,
            method: Method::Buy,
            place: o.place,
            opens: o.opens,
            closes: o.closes,
            service: self.seconds,
            price: o.price,
            benefit: 1200,
            commitment: 0,
            effort: 0,
            risk: 0,
            known_method: true,
            known_means: true,
            access: self.access,
            reservation: None,
        }
    }

    fn operation<'a>(self, offset: u32, action: Action<'a>) -> Operation<'a> {
        Operation {
            id: self.order + offset,
            actor: self.actor,
            revision: self.ledger.offer().revision,
            action,
        }
    }
}

pub(super) fn check(
    clock: &Clock,
    expected: Event,
    tick: &Tick,
    preview: Option<[u32; 4]>,
) -> Result<()> {
    let &[grant] = tick.resolved.as_slice() else {
        return Err(BAD);
    };
    if grant.event != expected || !grant.granted || tick.clock.now != expected.due {
        return Err(BAD);
    }
    if !tick.clock.events.is_empty()
        || tick.clock.seed != clock.seed
        || clock.cursor.checked_add(1) != Some(tick.clock.cursor)
    {
        return Err(BAD);
    }
    if preview.is_some_and(|words| words[0] != grant.draw) {
        return Err(BAD);
    }
    Ok(())
}

impl Run<'_> {
    fn advance(&self, current: &Clock, event: Event, preview: Option<[u32; 4]>) -> Result<Tick> {
        let mut clock = current.clone();
        clock.events.push(event);
        let tick = self
            .gpu
            .advance_pages(&clock, event.due, &[], self.block)?
            .tick;
        check(current, event, &tick, preview)?;
        Ok(tick)
    }

    fn next(&self, previous: &Tick, event: Event) -> Result<Tick> {
        self.advance(&previous.clock, event, Some(previous.next))
    }

    fn plan(&self, v: Visit<'_>, at: u32) -> Result<Plan> {
        let buyer = v.ledger.balance(v.actor).ok_or(MISSING)?.account;
        let situation = Situation {
            actor: v.actor,
            objective: v.order,
            at,
            place: v.ledger.offer().place,
            hunger: buyer.hunger,
            funds: buyer.cash,
        };
        let reaction = Mind::new(v.actor, [0; 10]).advance(self.gpu, at, &[], self.block)?;
        let view = crate::goals::View {
            map: self.map,
            map_revision: 1,
            alternatives: &[v.offer()],
            reaction: &reaction,
            review_at: v.ledger.offer().closes,
        };
        Goal::new(situation).plan(self.gpu, view, self.block)
    }

    fn authorize(&self, v: Visit<'_>, plan: Plan, grant: Resolution) -> Result<Permit> {
        let observed = Observed {
            offer: v.offer(),
            access: v.access,
            available: v.ledger.lot().free != 0,
            reservation: None,
        };
        let evidence = Evidence {
            map: self.map,
            observed: Some(observed),
            funds: v.ledger.balance(v.actor).ok_or(MISSING)?.account.cash,
            interrupted: false,
        };
        match plan.execute(self.gpu, grant, evidence, self.block)? {
            Outcome::Authorized(permit) => Ok(permit),
            _ => Err(DENIED),
        }
    }

    fn post(&self, prior: &Ledger, at: u32, op: Operation<'_>) -> Result<Ledger> {
        let next = prior.advance(self.gpu, at, &[op], self.block)?;
        let receipt = next.receipt(op.id).ok_or(BAD)?;
        if receipt.status != Status::Applied {
            return Err(DENIED);
        }
        Ok(next)
    }

    fn pay(&self, v: Visit<'_>, permit: &Permit, j: &Journey) -> Result<(Ledger, Claim)> {
        let hold = Action::Reserve {
            permit,
            until: j.payment,
            terms: Terms::Cash,
        };
        let reserved = self.post(v.ledger, j.meeting.end, v.operation(0, hold))?;
        let paid = self.post(&reserved, j.payment, v.operation(1, Action::Pay(v.order)))?;
        let claim = paid.receipt(v.order).and_then(|r| r.claim).ok_or(BAD)?;
        if claim.stage != State::Paid || claim.changed_at != j.payment || claim.amount != 0 {
            return Err(BAD);
        }
        Ok((paid, claim))
    }

    fn take(&self, v: Visit<'_>, paid: &Ledger, grant: Resolution) -> Result<Ledger> {
        let action = Action::Collect {
            order: v.order,
            grant,
            place: paid.offer().place,
            access: v.access,
        };
        let at = u32::try_from(grant.event.due).map_err(|_| BAD)?;
        let taken = self.post(paid, at, v.operation(2, action))?;
        let claim = taken.receipt(v.order).and_then(|r| r.claim).ok_or(BAD)?;
        if claim.stage != State::Taken || claim.changed_at != at || claim.pending.is_some() {
            return Err(BAD);
        }
        Ok(taken)
    }

    pub(super) fn complete(&self, v: Visit<'_>, j: Journey) -> Result<Delivery> {
        let key = u64::from(v.order) << 32;
        let out = j.outbound.event(key | 2, v.actor);
        let arrived = self.advance(v.clock, out, None)?;
        let plan = self.plan(v, arrived.clock.now as u32)?;
        if plan.stage() != Stage::Service {
            return Err(DENIED);
        }
        if plan.event().due != u64::from(j.meeting.end) {
            return Err(BAD);
        }
        let served = self.next(&arrived, plan.event())?;
        let permit = self.authorize(v, plan, served.resolved[0])?;
        let (paid, custody) = self.pay(v, &permit, &j)?;
        let pending = custody.pending.ok_or(BAD)?;
        if pending.due != j.inbound.departure {
            return Err(BAD);
        }
        let collected = self.next(&served, pending)?;
        let taken = self.take(v, &paid, collected.resolved[0])?;
        let home = self.next(&collected, j.inbound.event(key | 3, v.actor))?;
        let ledger = taken.advance(self.gpu, home.clock.now as u32, &[], self.block)?;
        Ok(Delivery {
            journey: j,
            agenda: [arrived, served, collected, home],
            custody,
            ledger,
        })
    }
}
