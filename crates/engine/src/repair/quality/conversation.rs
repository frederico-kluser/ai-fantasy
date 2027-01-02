//! Trusted coordinator for a single day's delivery, including an empty
//! appointment window. The device alone selects the source and recipients.
use super::*;
use crate::bulletins::{self, Circuit, Origin, Reading, RepairNotice, Version, Window};
#[cfg(test)]
mod tests;

/// Private fork before, during or after the three scheduled turns.
#[derive(Clone, PartialEq, Eq)]
pub struct Assessment<'a> {
    base: &'a Guild,
    circuit: Circuit,
}

fn error(reason: bulletins::Error) -> Error {
    match reason {
        bulletins::Error::Reference => Error::Reference,
        bulletins::Error::Device(e) => Error::Device(e),
    }
}

impl<'a> Assessment<'a> {
    // Only the sealed pre-speech cut may reattach its original guild.
    pub(in crate::repair) fn resume(base: &'a Guild, circuit: &'a Circuit) -> Self {
        Self {
            base,
            circuit: circuit.clone(),
        }
    }

    /// Complete trace for the coordinator. Export only authorized readings.
    #[must_use]
    pub fn circuit(&self) -> &Circuit {
        &self.circuit
    }

    /// Attempt one slot. Keep the previous cut to change only the window.
    ///
    /// # Errors
    /// Rejects a fourth slot, impossible bounds or a failed dispatch.
    pub fn step(&self, gpu: &LocalGpu, window: Window, block: u32) -> Result<Self> {
        let circuit = self.circuit.step(gpu, window, block).map_err(error)?;
        Ok(Self {
            base: self.base,
            circuit,
        })
    }
}

fn notice(w: Work) -> RepairNotice {
    let d = w.delivery;
    RepairNotice {
        day: d.day,
        index: d.index,
        customer: d.customer,
        provider: d.provider,
        place: d.place,
        start: d.start,
        end: d.end,
        price: d.price,
        observed: w.observed,
        expected: w.expected,
    }
}

fn notices(inspection: &Inspection, round: &Round) -> Result<Vec<RepairNotice>> {
    if inspection.day != round.day {
        return Err(Error::Reference);
    }
    match (inspection.work, round.deliveries.as_slice()) {
        (None, []) => Ok(Vec::new()),
        (Some(w), [d]) if w.delivery == *d && d.day == round.day => Ok(vec![notice(w)]),
        _ => Err(Error::Reference),
    }
}

fn opinion(actor: u32, reading: Reading, origin: Option<Origin>) -> Result<Option<Opinion>> {
    let Some(m) = reading.memory else {
        return Ok(None);
    };
    let fact = origin.ok_or(BAD)?;
    if !fact.repair || fact.subject != m.subject || fact.witness != m.source {
        return Err(BAD);
    }
    let version = match m.version {
        Version::Direct => 1,
        Version::Heard => 2,
        Version::Amended => 3,
    };
    Ok(Some(Opinion {
        actor,
        provider: m.subject,
        day: fact.day,
        index: fact.index,
        witness: m.source,
        version,
        receipt: m.local,
        weight: m.weight,
        at: m.at,
        effect: reading.proposal.effect,
    }))
}

impl Guild {
    /// Start a private conversation for the most recent quality close.
    /// Teaching and days with no service supply no commercial observation.
    /// Every branch starts with the same audited books.
    ///
    /// # Errors
    /// Rejects a foreign day, another profile, repeated publication, a
    /// mismatch with the original transfer or an unavailable device.
    pub fn conversation(&self, gpu: &LocalGpu, day: &Day, block: u32) -> Result<Assessment<'_>> {
        let latest = self.inspection().ok_or(Error::Reference)?;
        let round = self.history.last().ok_or(Error::Reference)?;
        let last = self.conversations().last().and_then(|c| c.turn(3));
        if latest.day != day.start || last.is_some_and(|t| t.at >= day.start) {
            return Err(Error::Reference);
        }
        let list = notices(latest, round)?;
        let market = if day.start == 0 {
            self.before_training().ok_or(Error::Reference)?
        } else {
            self.market()
        };
        let circuit = Circuit::repair(gpu, market, day, &list, block).map_err(error)?;
        Ok(Assessment {
            base: self,
            circuit,
        })
    }

    /// Keep the three slots, including silence. Each informed resident
    /// receives only the latest supported assessment of this subject. Earlier
    /// versions remain in the private trace. Other evidence is preserved.
    ///
    /// # Errors
    /// Refuses an incomplete conversation, another branch or a second
    /// application of the same observations.
    pub fn with_assessment(&self, assessment: &Assessment<'_>) -> Result<Self> {
        let c = assessment.circuit();
        if assessment.base != self || c.turn(3).is_none() {
            return Err(Error::Reference);
        }
        let mut next = self.clone();
        for r in self.market.books() {
            let view = c.read(r.actor).ok_or(BAD)?;
            if let Some(entry) = opinion(r.actor, view, c.origin())? {
                next.opinions.entries.push(entry);
            }
        }
        next.opinions.conversations.push(c.clone());
        Ok(next)
    }

    /// Private chronological receipts, including turns without an audience.
    #[must_use]
    pub fn conversations(&self) -> &[Circuit] {
        &self.opinions.conversations
    }
}
