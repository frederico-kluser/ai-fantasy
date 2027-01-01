//! Bind the agenda resolution to one pending step. Preserve the GPU's
//! elapsed time, actual location and disposition of the proposal.
use super::*;
const REPLY: SocietyError = SocietyError::Reply;

fn edge(r: &Route) -> [u32; 5] {
    [
        r.id,
        r.from,
        r.to,
        r.seconds as u32,
        (r.seconds >> 32) as u32,
    ]
}

fn reservation(r: Option<Reservation>) -> Result<[u32; 4]> {
    match r {
        None => Ok([0; 4]),
        Some(x) if x.id > 0 => Ok([x.id, x.actor, x.offer, x.until]),
        _ => Err(Error::Shape.into()),
    }
}

fn terms(p: &Proposal, o: Observed, words: &mut [u32]) -> Result<()> {
    let a = p.offer;
    let b = o.offer;
    words[9..15].copy_from_slice(&[
        a.id,
        a.revision,
        a.place,
        a.price,
        p.quote.finish,
        a.reservation.unwrap_or(0),
    ]);
    words[15..20].copy_from_slice(&[
        b.id,
        b.revision,
        b.price,
        u32::from(o.access),
        u32::from(o.available),
    ]);
    words[22..26].copy_from_slice(&reservation(o.reservation)?);
    words[28..35].copy_from_slice(&[
        a.opens, a.closes, a.service, b.opens, b.closes, b.service, b.place,
    ]);
    Ok(())
}

fn reason(tag: u32) -> Result<Option<Review>> {
    const TAGS: [Option<Review>; 10] = [
        None,
        Some(Review::Due),
        Some(Review::Route),
        Some(Review::Interrupted),
        Some(Review::Denied),
        Some(Review::Door),
        Some(Review::Terms),
        Some(Review::Unavailable),
        Some(Review::Funds),
        Some(Review::Reservation),
    ];
    TAGS.get(tag as usize).copied().ok_or(REPLY)
}

impl Plan {
    pub(super) fn check(&self, resolution: Resolution, evidence: Evidence<'_>) -> Result<Vec<u32>> {
        if resolution.event != self.event || evidence.map.routes().len() > 32 {
            return Err(Error::Shape.into());
        }
        let s = self.goal.state;
        let mut words = vec![0; 35];
        words[..9].copy_from_slice(&[
            1,
            s.actor,
            s.objective,
            self.goal.revision,
            s.at,
            s.place,
            self.stage as u32,
            self.event.due as u32,
            u32::from(resolution.granted),
        ]);
        match (&self.proposal, evidence.observed) {
            (Some(p), Some(o)) => terms(p, o, &mut words)?,
            (None, None) => {}
            _ => return Err(Error::Shape.into()),
        }
        words[20] = u32::from(evidence.interrupted);
        words[21] = evidence.funds;
        words[26] = self.path.len() as u32;
        words[27] = evidence.map.routes().len() as u32;
        for r in self.path.iter().chain(evidence.map.routes()) {
            words.extend(edge(r));
        }
        Ok(words)
    }

    fn site(&self, place: u32, review: Option<Review>) -> bool {
        let start = self.goal.state.place;
        match review {
            Some(Review::Denied | Review::Due) => place == start,
            Some(Review::Route) => self.path.iter().any(|r| r.from == place),
            _ => self
                .proposal
                .as_ref()
                .is_some_and(|p| p.offer.place == place),
        }
    }

    fn committed(
        &self,
        resolution: Resolution,
        row: &[u32; 8],
        review: Option<Review>,
    ) -> Result<Goal> {
        let &[tag, _, place, spent, revision, _, _, funds] = row;
        if tag != 1 || self.goal.revision.checked_add(1) != Some(revision) {
            return Err(REPLY);
        }
        if self.event.start.checked_add(spent.into()) != Some(self.event.due) {
            return Err(REPLY);
        }
        if !self.site(place, review) || (review == Some(Review::Due)) != (self.stage == Stage::Wait)
        {
            return Err(REPLY);
        }
        let mut goal = self.goal.clone();
        goal.state.at = self.event.due as u32;
        goal.state.place = place;
        goal.state.funds = funds;
        goal.revision = revision;
        goal.history.push(Attempt {
            stage: self.stage,
            proposal: self.proposal.clone(),
            resolution,
            spent,
            place,
            review,
        });
        Ok(goal)
    }

    pub(super) fn confirm(&self, resolution: Resolution, reply: &[u32]) -> Result<Outcome> {
        let row: &[u32; 8] = reply.try_into().map_err(|_| REPLY)?;
        let review = reason(row[1])?;
        if self.stage != Stage::Wait && (review == Some(Review::Denied)) == resolution.granted {
            return Err(REPLY);
        }
        let goal = self.committed(resolution, row, review)?;
        if review.is_some() {
            if row[5..7] != [0, 0] {
                return Err(REPLY);
            }
            return Ok(Outcome::Replan(goal));
        }
        if !resolution.granted {
            return Err(REPLY);
        }
        let proposal = self.proposal.clone().ok_or(REPLY)?;
        match self.stage {
            Stage::Travel if row[5..7] == [proposal.quote.finish, proposal.offer.id] => {
                let event = goal.event(Stage::Service, row[5], row[6]);
                Ok(Outcome::Continue(Self {
                    goal,
                    stage: Stage::Service,
                    event,
                    proposal: Some(proposal),
                    assessments: self.assessments.clone(),
                    path: vec![],
                }))
            }
            Stage::Service if row[5..7] == [0, 0] => Ok(Outcome::Authorized(Permit {
                proposal,
                resolution,
                goal,
            })),
            _ => Err(REPLY),
        }
    }
}
