//! Stage each private successor with all of its notices before publication.
use super::*;
use crate::delegation::Filter;

impl<'a> Session<'a> {
    /// Start a paid pickup under the explicit physical control in the origin.
    ///
    /// # Errors
    /// Rejects invalid scope, unknown position, unusable paid origin or failed
    /// routing, agenda, projection or delivery on the selected device.
    pub fn pickup(
        gpu: &'a LocalGpu,
        origin: Origin<'a>,
        audience: Audience,
        block: u32,
    ) -> Result<Self> {
        let device = Device {
            gpu,
            block,
            sites: origin.map.places(),
        };
        let mode = match origin.control {
            Control::Engine => Mode::Engine,
            Control::Delegated => Mode::Delegated,
        };
        let binding = Binding {
            key: origin.key,
            viewer: audience.viewer,
            focus: audience.focus,
            mode,
        };
        let catalog = device.catalog(binding, false)?;
        let walk = Walk::issue(gpu, origin, block)?;
        let mut journal = Journal::new(binding.key, binding.viewer);
        journal.push(device.project(binding, walk.fact(Phase::Departure))?);
        Ok(Self {
            device,
            binding,
            catalog,
            journal,
            attempt: Attempt::Walk(Box::new(walk)),
        })
    }

    /// Register an assigned counter. The service only runs after a request.
    ///
    /// # Errors
    /// Rejects invalid scope, unknown sites or an unavailable transport.
    pub fn market(
        gpu: &'a LocalGpu,
        service: Service<'a>,
        audience: Audience,
        block: u32,
    ) -> Result<Self> {
        let device = Device {
            gpu,
            block,
            sites: service.village.map().places(),
        };
        let binding = Binding {
            key: service.key,
            viewer: audience.viewer,
            focus: audience.focus,
            mode: Mode::Service,
        };
        let catalog = device.catalog(binding, false)?;
        let journal = Journal::new(binding.key, binding.viewer);
        Ok(Self {
            device,
            binding,
            catalog,
            journal,
            attempt: Attempt::Market(service, None),
        })
    }

    /// Borrow the connection again without losing accepted events or requests.
    pub fn connect(&mut self) -> Client<'_, 'a> {
        Client(self)
    }

    /// Private paid continuation, accessible only to the owner.
    #[must_use]
    pub fn walk(&self) -> Option<&delegation::Session<'a>> {
        match &self.attempt {
            Attempt::Walk(w) => Some(&w.session),
            Attempt::Market(..) => None,
        }
    }

    /// Private service successor, only after the entire trip was committed.
    #[must_use]
    pub fn delivery(&self) -> Option<&Delivery> {
        match &self.attempt {
            Attempt::Market(_, delivery) => delivery.as_deref(),
            Attempt::Walk(_) => None,
        }
    }

    pub(super) fn closed(&self) -> bool {
        match &self.attempt {
            Attempt::Walk(w) => w.session.receipt().is_some(),
            Attempt::Market(_, delivery) => delivery.is_some(),
        }
    }

    /// Create a new branch of an outstanding delegated walk. The child
    /// inherits the confirmed projection with new cursor and request identities.
    ///
    /// # Errors
    /// Rejects an ineligible attempt, conflicting branch or failed submission.
    pub fn fork(&self, branch: u64) -> Result<Self> {
        let Attempt::Walk(w) = &self.attempt else {
            return Err(DENIED);
        };
        w.session.pending().ok_or(DENIED)?;
        let session = w.session.fork(self.device.gpu, branch, self.device.block)?;
        let key = session.pending().ok_or(BAD)?.key();
        if session.parent() != Some(self.binding.key) || key.branch != branch {
            return Err(BAD);
        }
        let binding = Binding {
            key,
            ..self.binding
        };
        let mut journal = Journal::new(key, binding.viewer);
        for message in &self.journal.events {
            journal.push(Some(message.notice.clone()));
        }
        let walk = Walk {
            session,
            path: w.path.clone(),
            actor: w.actor,
        };
        Ok(Self {
            device: self.device,
            binding,
            catalog: self.catalog.clone(),
            journal,
            attempt: Attempt::Walk(Box::new(walk)),
        })
    }

    /// Owner-only clock control. A witness can receive later observations
    /// without gaining the right to operate the clock through [Client].
    ///
    /// # Errors
    /// Rejects completed or non-walking attempts, time reversal or failed projection.
    pub fn advance(&mut self, until: u32, condition: Condition) -> Result<Frontier> {
        let Attempt::Walk(w) = &self.attempt else {
            return Err(DENIED);
        };
        let filter = match condition {
            Condition::Resident => Filter::Actor(w.actor),
            Condition::Arrival => Filter::None,
        };
        let mut session = w.session.clone();
        let pause = session.advance(self.device.gpu, until, filter, self.device.block)?;
        self.commit_walk(session)?;
        Ok(Frontier {
            at: pause.at,
            revision: pause.revision,
            reason: pause.reason,
        })
    }

    fn commit_walk(&mut self, session: delegation::Session<'a>) -> Result<()> {
        let Attempt::Walk(w) = &mut self.attempt else {
            return Err(BAD);
        };
        if let Some(receipt) = session.receipt() {
            let fact = w.fact(Phase::Outcome(receipt.finding, receipt.collection.at));
            if fact.point()?[1] != receipt.place || receipt.report.key != self.binding.key {
                return Err(BAD);
            }
            let notice = self.device.project(self.binding, fact)?;
            let catalog = self.device.catalog(self.binding, true)?;
            self.journal.push(notice);
            self.catalog = catalog;
        }
        w.session = session;
        Ok(())
    }

    pub(super) fn report(&mut self, reply: WalkReply) -> Result<&Message> {
        if !self.catalog.report {
            return Err(DENIED);
        }
        let mut session = self.walk().ok_or(BAD)?.clone();
        let existing = session.receipt();
        let receipt = session.reply(self.device.gpu, reply, self.device.block)?;
        match existing {
            Some(first) if first != receipt => return Err(BAD),
            Some(_) => {}
            None => self.commit_walk(session)?,
        }
        self.journal.events.last().ok_or(BAD)
    }

    pub(super) fn purchase(&mut self, code: u32) -> Result<&Message> {
        let Attempt::Market(service, delivered) = &mut self.attempt else {
            return Err(DENIED);
        };
        let visit = service.visit;
        let input = [code, visit.ledger.offer().place, visit.shown.into()];
        let shown = self
            .device
            .request(self.binding, delivered.is_some(), input)?;
        let visit = Visit { shown, ..visit };
        let trip = service
            .village
            .visit(self.device.gpu, visit, self.device.block)?;
        let mut journal = self.journal.clone();
        for fact in service.facts(&trip.delivery, trip.display.counter.is_some()) {
            journal.push(self.device.project(self.binding, fact)?);
        }
        let catalog = self.device.catalog(self.binding, true)?;
        *delivered = Some(Box::new(trip.delivery));
        self.catalog = catalog;
        self.journal = journal;
        self.journal.events.last().ok_or(BAD)
    }
}

impl<'a> Walk<'a> {
    fn issue(gpu: &LocalGpu, origin: Origin<'a>, block: u32) -> Result<Self> {
        let actor = origin
            .ledger
            .receipt(origin.order)
            .ok_or(SocietyError::Refused(Refusal::Missing))?
            .actor;
        let (session, path) = delegation::Session::issue_trip(gpu, origin, block)?;
        Ok(Self {
            session,
            path,
            actor,
        })
    }

    fn fact(&self, phase: Phase) -> Fact<'_> {
        Fact {
            path: &self.path,
            actor: self.actor,
            phase,
            shown: true,
        }
    }
}

impl Service<'_> {
    fn facts<'d>(&self, delivery: &'d Delivery, shown: bool) -> [Fact<'d>; 3] {
        let path = &delivery.journey.outbound;
        let departure = Fact {
            path,
            actor: self.visit.actor,
            phase: Phase::Departure,
            shown,
        };
        [
            departure,
            Fact {
                phase: Phase::Counter,
                ..departure
            },
            Fact {
                path: &delivery.journey.inbound,
                phase: Phase::Return,
                ..departure
            },
        ]
    }
}
