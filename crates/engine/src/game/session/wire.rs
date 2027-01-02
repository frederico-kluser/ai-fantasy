//! HCS1 program 20. Reject substitutions, stale visibility and private fields
//! before promoting a projection into the immutable journal.
use super::*;

fn narrow(t: u64) -> Result<u32> {
    u32::try_from(t).map_err(|_| SocietyError::Refused(Refusal::Time))
}

impl Binding {
    pub(super) fn frame(self, operation: u32, sites: &[u32], closed: bool) -> Result<Vec<u32>> {
        if !(1..=16).contains(&sites.len()) {
            return Err(SocietyError::Refused(Refusal::Capacity));
        }
        let area = self.focus.active;
        let mut row = vec![
            operation,
            self.mode as u32,
            u32::from(self.viewer != Viewer::Presenter),
            self.focus.player,
            area.is_some().into(),
            area.unwrap_or_default(),
            closed.into(),
            sites.len() as u32,
        ];
        row.extend(sites);
        Ok(row)
    }

    pub(super) fn catalog(
        self,
        sites: &[u32],
        closed: bool,
        reply: &[u32],
    ) -> Result<Capabilities> {
        let input = self.frame(0, sites, closed)?;
        let (r, places) = reply.split_first_chunk::<9>().ok_or(BAD)?;
        if r[..5] != input[1..6] || r[8] != input[7] || places != sites {
            return Err(BAD);
        }
        if !sites.contains(&self.focus.player)
            || self.focus.active.is_some_and(|id| !sites.contains(&id))
        {
            return Err(BAD);
        }
        let advance = matches!(r[5], 1);
        let report = matches!(r[6], 1);
        let service = match r[7] {
            0 => None,
            MEAL => Some(MEAL),
            _ => return Err(BAD),
        };
        self.permissions(closed, [r[5], r[6], r[7]])?;
        Ok(Capabilities {
            places: places.to_vec(),
            advance,
            report,
            service,
        })
    }

    fn permissions(self, closed: bool, flags: [u32; 3]) -> Result<()> {
        let open = u32::from(!closed);
        let legal = match (self.viewer, self.mode) {
            (Viewer::Witness(_), Mode::Engine) => [0, 0, 0],
            (Viewer::Witness(_), _) => return Err(BAD),
            (_, Mode::Engine) => [open, 0, 0],
            (_, Mode::Delegated) => [open, 1, 0],
            (_, Mode::Service) => [0, 0, open],
        };
        (flags == legal).then_some(()).ok_or(BAD)
    }

    pub(super) fn request(self, input: [u32; 3], closed: bool, reply: &[u32]) -> Result<bool> {
        let [service, place, represented] = input;
        if closed || self.mode != Mode::Service || self.viewer != Viewer::Presenter {
            return Err(BAD);
        }
        if service != MEAL || !matches!(reply, [MEAL, site, 0..=1] if *site == place) {
            return Err(BAD);
        }
        let shown = reply[2] == 1;
        if shown != (represented == 1 && self.focus.active == Some(place)) {
            return Err(BAD);
        }
        Ok(shown)
    }
}

impl Device<'_> {
    fn send(self, row: &[u32]) -> Result<Vec<u32>> {
        self.gpu.resolve(Program::Session, row, self.block)
    }

    pub(super) fn catalog(self, b: Binding, closed: bool) -> Result<Capabilities> {
        let row = b.frame(0, self.sites, closed)?;
        b.catalog(self.sites, closed, &self.send(&row)?)
    }

    pub(super) fn request(self, b: Binding, closed: bool, input: [u32; 3]) -> Result<bool> {
        let mut row = b.frame(1, self.sites, closed)?;
        row.extend(input);
        b.request(input, closed, &self.send(&row)?)
    }

    pub(super) fn project(self, b: Binding, fact: Fact<'_>) -> Result<Option<Notice>> {
        let mut row = b.frame(2, self.sites, false)?;
        fact.append(&mut row)?;
        fact.read(b, &self.send(&row)?)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Phase {
    Departure,
    Outcome(Finding, u32),
    Counter,
    Return,
}

impl Phase {
    fn tag(self) -> u32 {
        match self {
            Self::Departure => 0,
            Self::Outcome(Finding::Collected, _) => 1,
            Self::Outcome(Finding::Obstacle, _) => 2,
            Self::Outcome(Finding::Door, _) => 3,
            Self::Outcome(Finding::Expired, _) => 4,
            Self::Outcome(Finding::Contested, _) => 5,
            Self::Counter => 6,
            Self::Return => 7,
        }
    }

    fn kind(self, code: u32) -> Result<Kind> {
        Ok(match (self, code) {
            (Self::Departure, 0) => Kind::Departure,
            (Self::Counter | Self::Outcome(Finding::Collected, _), 1) => Kind::Arrival,
            (Self::Outcome(f, _), 2) if f != Finding::Collected => Kind::Stopped,
            (Self::Return, 3) => Kind::Return,
            _ => return Err(BAD),
        })
    }

    fn cause(self, code: u32, viewer: Viewer) -> Result<Option<Cause>> {
        Ok(match (viewer, self.tag(), code) {
            (Viewer::Witness(_), _, 0) | (_, 0 | 6, 0) => None,
            (Viewer::Presenter, 1, 1) => Some(Cause::Collected),
            (Viewer::Presenter, 2, 2) => Some(Cause::Obstacle),
            (Viewer::Presenter, 3, 3) => Some(Cause::Door),
            (Viewer::Presenter, 4 | 5, 4) => Some(Cause::Unavailable),
            (Viewer::Presenter, 7, 5) => Some(Cause::Delivered),
            _ => return Err(BAD),
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Fact<'a> {
    pub path: &'a Itinerary,
    pub actor: u32,
    pub phase: Phase,
    pub shown: bool,
}

impl Fact<'_> {
    pub(super) fn point(self) -> Result<[u32; 2]> {
        let path = self.path;
        Ok(match self.phase {
            Phase::Departure => [narrow(path.departure)?, path.from],
            Phase::Outcome(Finding::Obstacle, at) => {
                if u64::from(at) < path.departure {
                    return Err(BAD);
                }
                [at, path.from]
            }
            Phase::Outcome(_, at) => {
                if u64::from(at) < path.arrival {
                    return Err(BAD);
                }
                [at, path.to]
            }
            Phase::Counter | Phase::Return => [narrow(path.arrival)?, path.to],
        })
    }

    pub(super) fn append(self, row: &mut Vec<u32>) -> Result<()> {
        let path = self.path;
        if !(1..=15).contains(&path.routes.len()) {
            return Err(BAD);
        }
        row.extend([
            self.phase.tag(),
            self.actor,
            path.from,
            path.to,
            narrow(path.departure)?,
            narrow(path.arrival)?,
        ]);
        row.extend(self.point()?);
        row.extend([self.shown.into(), path.routes.len() as u32]);
        row.extend(&path.routes);
        Ok(())
    }

    fn route(self, r: &[u32; 10], edges: &[u32], viewer: Viewer) -> Result<Option<Route>> {
        let exposed =
            matches!(self.phase, Phase::Departure) && self.shown && viewer == Viewer::Presenter;
        if !exposed {
            return (r[5..] == [0; 5] && edges.is_empty())
                .then_some(None)
                .ok_or(BAD);
        }
        if r[5] != 1 || r[6] != self.path.to || u64::from(r[8]) != self.path.arrival {
            return Err(BAD);
        }
        if r[7] == 0 || r[2].checked_add(r[7]) != Some(r[8]) {
            return Err(BAD);
        }
        if r[9] as usize != edges.len() || edges != self.path.routes {
            return Err(BAD);
        }
        Ok(Some(Route {
            destination: r[6],
            duration: r[7],
            deadline: r[8],
            edges: edges.to_vec(),
        }))
    }

    pub(super) fn read(self, b: Binding, reply: &[u32]) -> Result<Option<Notice>> {
        let point = self.point()?;
        let absent = b.viewer != Viewer::Presenter && b.focus.player != point[1];
        if absent || (!self.shown && matches!(self.phase, Phase::Counter)) {
            return reply.is_empty().then_some(None).ok_or(BAD);
        }
        let (r, edges) = reply.split_first_chunk::<10>().ok_or(BAD)?;
        if r[1] != self.actor || r[2..4] != point {
            return Err(BAD);
        }
        let kind = self.phase.kind(r[0])?;
        let cause = self.phase.cause(r[4], b.viewer)?;
        let route = self.route(r, edges, b.viewer)?;
        Ok(Some(Notice {
            actor: r[1],
            at: r[2],
            place: r[3],
            kind,
            cause,
            route,
        }))
    }
}
