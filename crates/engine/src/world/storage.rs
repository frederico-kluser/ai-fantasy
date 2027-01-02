//! Canonical private evidence. The file is a replay witness, never a source
//! of decisions. Every embedded output is compared with the device result.
use super::*;

pub(super) fn histories(lives: &[PersonalHistory; 2]) -> Result<Vec<u8>> {
    wire::records(&[lives[0].save()?, lives[1].save()?])
}

fn projections(messages: &[Message]) -> Vec<u8> {
    let mut words = vec![messages.len() as u32];
    for message in messages {
        let n = &message.notice;
        words.extend([
            n.actor,
            n.at,
            n.place,
            n.kind as u32,
            n.cause.map_or(0, |c| 1 + c as u32),
        ]);
        if let Some(r) = &n.route {
            words.extend([
                1,
                r.destination,
                r.duration,
                r.deadline,
                r.edges.len() as u32,
            ]);
            words.extend(&r.edges);
        } else {
            words.push(0);
        }
    }
    words.into_iter().flat_map(u32::to_le_bytes).collect()
}

impl World<'_> {
    /// Export the original visit, the entire accepted command stream and the
    /// confirmed continuation. Store privately in authenticated storage.
    ///
    /// # Errors
    /// Rejects missing records or an oversized generation.
    pub fn save(&self) -> Result<Vec<u8>> {
        let r = &self.root;
        let trace = self.month().map_or_else(|| vec![0], Month::trace);
        let parts: [&[u8]; wire::FIELDS] = [
            &r.census.save(),
            &r.market,
            &r.prices,
            &r.lives,
            &wire::commands(&self.steps),
            &histories(&self.lives)?,
            &self.walk().save(),
            &self.walk().confirmed(),
            &projections(self.scene.messages()),
            &trace,
        ];
        wire::pack(r.profile, &parts)
    }

    /// Publish a complete private generation under a fresh name in a trusted directory.
    ///
    /// # Errors
    /// Rejects an existing destination, invalid generation or filesystem failure.
    #[cfg(unix)]
    pub fn publish(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        wire::publish(path.as_ref(), &self.save()?)
    }

    fn replay(mut self, steps: Vec<Step>) -> Result<Self> {
        for step in steps {
            match step {
                Step::Fork(branch) => self = self.fork(branch)?,
                Step::Answer(reply) => {
                    self.answer(reply)?;
                }
                Step::Finish => self.finish(Order::Reverse)?,
            }
        }
        Ok(self)
    }
}

fn check_histories(bytes: &[u8]) -> Result<()> {
    let lives = wire::split(bytes)?;
    if lives.len() != 2 || lives.iter().any(|entry| !entry.starts_with(b"HCL1LE\r\n")) {
        return Err(Error::Format);
    }
    Ok(())
}

fn preflight(parts: &[&[u8]]) -> Result<Vec<Step>> {
    if parts[1].len() > MARKET_LIMIT
        || !parts[2].starts_with(b"HCE1LE\r\n")
        || !parts[6].starts_with(b"HCD1")
    {
        return Err(Error::Format);
    }
    let market = wire::split(parts[1])?;
    if market.len() != 2 || market[1].len() != 96 || wire::split(market[0])?.len() < 3 {
        return Err(Error::Format);
    }
    check_histories(parts[3])?;
    check_histories(parts[5])?;
    let steps = wire::steps(parts[4])?;
    let closed = steps.last() == Some(&Step::Finish);
    if (closed && !parts[9].starts_with(b"HCX2")) || (!closed && parts[9] != [0]) {
        return Err(Error::Format);
    }
    Ok(steps)
}

impl<'a> Archive<'a> {
    /// Check envelope, profile and commands, then reconstruct the census
    /// independently. The result remains provisional until [Self::resume].
    ///
    /// # Errors
    /// Rejects failed reads, incompatible rules or a damaged visit.
    pub fn read(gpu: &'a LocalGpu, profile: u64, input: impl Read, block: u32) -> Result<Self> {
        let mut bytes = Vec::new();
        input.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
        let parts = wire::decode(profile, &bytes)?;
        let steps = preflight(&parts)?;
        let census = Census::reopen(gpu, parts[0], block)?;
        Ok(Self {
            gpu,
            profile,
            bytes,
            steps,
            census,
            block,
        })
    }

    /// Verified visit for obtaining an independent market and paid cut.
    #[must_use]
    pub fn census(&self) -> &Census {
        &self.census
    }

    /// Admit only an exact replay. Supply newly confirmed outputs from
    /// the same recipe, including the same map, key and paid entitlement.
    ///
    /// # Errors
    /// Rejects any failed command or difference across all private sections.
    pub fn resume(self, purchase: Purchase<'a>) -> Result<World<'a>> {
        let world = World::start(self.gpu, self.profile, self.census, purchase, self.block)?;
        let resumed = world.replay(self.steps)?;
        if resumed.save()? != self.bytes {
            return Err(Error::Mismatch);
        }
        Ok(resumed)
    }
}
