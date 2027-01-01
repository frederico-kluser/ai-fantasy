//! Typed transport for private ranking. MAP-02 alone prices the paths.
use super::*;
const REPLY: SocietyError = SocietyError::Reply;
const RANGE: SocietyError = SocietyError::Refused(Refusal::Range);

fn trip(value: std::result::Result<Itinerary, RouteError>) -> Result<Option<Itinerary>> {
    match value {
        Ok(route) => {
            u32::try_from(route.arrival).map_err(|_| RANGE)?;
            Ok(Some(route))
        }
        Err(RouteError::Refused(Refusal::Missing)) => Ok(None),
        Err(RouteError::Refused(other)) => Err(SocietyError::Refused(other)),
        Err(RouteError::Transport(error)) => Err(error.into()),
        Err(RouteError::UnknownPlace(_)) => Err(Error::Shape.into()),
    }
}

fn record(a: Alternative, route: Option<&Itinerary>) -> [u32; 16] {
    let known =
        u32::from(a.known_method) | u32::from(a.known_means) << 1 | u32::from(a.access) << 2;
    [
        a.id,
        a.method as u32,
        a.place,
        a.revision,
        a.opens,
        a.closes,
        a.service,
        a.price,
        a.benefit,
        a.commitment,
        a.effort,
        a.risk,
        known,
        a.reservation.unwrap_or(0),
        route.map_or(0, |r| r.arrival as u32),
        u32::from(route.is_some()),
    ]
}

fn log(item: &Attempt) -> [u32; 4] {
    let reason = item.review.map_or(0, |r| r as u32);
    match &item.proposal {
        Some(plan) => [
            plan.offer.id,
            plan.offer.revision,
            plan.map_revision,
            reason,
        ],
        None => [0, 0, 0, reason],
    }
}

fn excluded(tag: u32) -> Result<Exclusion> {
    Ok(match tag {
        1 => Exclusion::Method,
        2 => Exclusion::Means,
        3 => Exclusion::Access,
        4 => Exclusion::Invalidated,
        5 => Exclusion::NoRoute,
        6 => Exclusion::Funds,
        7 => Exclusion::Satisfied,
        8 => Exclusion::Closed,
        _ => return Err(REPLY),
    })
}

fn assessment(a: Alternative, row: &[u32; 7], now: u32) -> Result<Assessment> {
    let &[id, tag, finish, time, price, risk, value] = row;
    if id != a.id {
        return Err(REPLY);
    }
    let result = if tag == 0 {
        if time == 0 || now.checked_add(time) != Some(finish) || finish > a.closes {
            return Err(REPLY);
        }
        Ok(Quote {
            finish,
            time,
            price,
            risk,
            utility: value as i32,
        })
    } else {
        if row[3..] != [0; 4] || (tag != 8 && finish != 0) {
            return Err(REPLY);
        }
        Err(excluded(tag)?)
    };
    Ok(Assessment { id, result })
}

fn scores(view: View<'_>, rows: &[u32], now: u32) -> Result<Vec<Assessment>> {
    if rows.len() != 7 * view.alternatives.len() {
        return Err(REPLY);
    }
    view.alternatives
        .iter()
        .zip(rows.as_chunks::<7>().0)
        .map(|(&offer, row)| assessment(offer, row, now))
        .collect()
}

fn path(map: WorldMap<'_>, trip: &Itinerary) -> Result<Vec<Route>> {
    trip.routes
        .iter()
        .map(|id| {
            map.routes()
                .iter()
                .find(|r| r.id == *id)
                .copied()
                .ok_or(REPLY)
        })
        .collect()
}

impl Goal {
    pub(super) fn admit(&self, view: View<'_>) -> Result<()> {
        if view.alternatives.len() > 16 || self.history.len() >= 64 {
            return Err(SocietyError::Refused(Refusal::Capacity));
        }
        if !view.map.places().contains(&self.state.place)
            || view.alternatives.iter().any(|a| a.reservation == Some(0))
        {
            return Err(Error::Shape.into());
        }
        Ok(())
    }

    pub(super) fn routes(
        &self,
        gpu: &LocalGpu,
        view: View<'_>,
        block: u32,
    ) -> Result<Vec<Option<Itinerary>>> {
        view.alternatives
            .iter()
            .map(|a| {
                let endpoints = [self.state.place, a.place];
                trip(gpu.route(view.map, endpoints, self.state.at.into(), block))
            })
            .collect()
    }

    pub(super) fn choices(&self, view: View<'_>, routes: &[Option<Itinerary>]) -> Vec<u32> {
        let s = self.state;
        let mut words = vec![
            0,
            s.actor,
            s.objective,
            self.revision,
            s.at,
            s.place,
            s.hunger.points,
            s.hunger.remainder,
            s.funds,
            view.review_at,
            view.map_revision,
            view.reaction.resident,
            view.reaction.at,
            view.reaction.goal as u32,
            view.alternatives.len() as u32,
            self.history.len() as u32,
        ];
        for (&a, route) in view.alternatives.iter().zip(routes) {
            words.extend(record(a, route.as_ref()));
        }
        for item in &self.history {
            words.extend(log(item));
        }
        words
    }

    pub(super) fn event(&self, stage: Stage, due: u32, resource: u32) -> Event {
        Event {
            id: (u64::from(self.state.objective) << 32) | u64::from(self.revision),
            actor: self.state.actor,
            phase: if stage == Stage::Service { 4 } else { 0 },
            resource,
            priority: 0,
            start: self.state.at.into(),
            due: due.into(),
        }
    }

    pub(super) fn selected(
        &self,
        view: View<'_>,
        routes: &[Option<Itinerary>],
        reply: &[u32],
    ) -> Result<Plan> {
        let (&[tag, selected, step, revision, due, resource], rows) =
            reply.split_first_chunk::<6>().ok_or(REPLY)?;
        if tag != 0 || revision != self.revision || due <= self.state.at {
            return Err(REPLY);
        }
        let assessments = scores(view, rows, self.state.at)?;
        let plan = Plan {
            goal: self.clone(),
            stage: Stage::Wait,
            event: self.event(Stage::Wait, due, resource),
            proposal: None,
            assessments,
            path: vec![],
        };
        if selected == 0 {
            if [step, due, resource] != [0, view.review_at, 0] {
                return Err(REPLY);
            }
            return Ok(plan);
        }
        selected_plan(plan, view, routes, (selected - 1) as usize, step)
    }
}

fn selected_plan(
    mut plan: Plan,
    view: View<'_>,
    routes: &[Option<Itinerary>],
    index: usize,
    step: u32,
) -> Result<Plan> {
    let goal = &plan.goal;
    let route = routes.get(index).and_then(Option::as_ref).ok_or(REPLY)?;
    let quote = plan
        .assessments
        .get(index)
        .ok_or(REPLY)?
        .result
        .map_err(|_| REPLY)?;
    let offer = view.alternatives[index];
    let stage = step_kind(step, &plan.event, route, offer, quote)?;
    plan.path = path(view.map, route)?;
    plan.event = goal.event(stage, plan.event.due as u32, plan.event.resource);
    plan.stage = stage;
    plan.proposal = Some(Proposal {
        actor: goal.state.actor,
        objective: goal.state.objective,
        revision: goal.revision,
        map_revision: view.map_revision,
        offer,
        itinerary: route.clone(),
        quote,
    });
    Ok(plan)
}

fn step_kind(
    tag: u32,
    event: &Event,
    route: &Itinerary,
    a: Alternative,
    q: Quote,
) -> Result<Stage> {
    if q.utility <= 0 || route.to != a.place || route.departure != event.start {
        return Err(REPLY);
    }
    match tag {
        1 if event.resource == 0
            && event.due == route.arrival
            && route.arrival < u64::from(q.finish) =>
        {
            Ok(Stage::Travel)
        }
        2 if event.resource == a.id
            && route.routes.is_empty()
            && event.due == u64::from(q.finish) =>
        {
            Ok(Stage::Service)
        }
        _ => Err(REPLY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_route_errors_when_encoding_then_only_missing_becomes_no_path() {
        assert_eq!(trip(Err(RouteError::Refused(Refusal::Missing))), Ok(None));
        assert_eq!(trip(Err(RouteError::Refused(Refusal::Range))), Err(RANGE));
        assert_eq!(
            trip(Err(RouteError::UnknownPlace(1))),
            Err(Error::Shape.into())
        );
        assert_eq!(
            trip(Err(RouteError::Transport(Error::Worker))),
            Err(Error::Worker.into())
        );
    }

    #[test]
    fn given_a_long_trip_when_encoding_then_preserve_time_without_truncation() {
        let mut route = Itinerary {
            from: 1,
            to: 2,
            departure: 100,
            arrival: u32::MAX.into(),
            routes: vec![8],
        };
        assert_eq!(trip(Ok(route.clone())), Ok(Some(route.clone())));
        route.arrival += 1;
        assert_eq!(trip(Ok(route)), Err(RANGE));
    }
}
