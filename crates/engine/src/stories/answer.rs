//! Preserve the original turn, including interruptions, alongside the input
//! actually delivered to the prospective creditor.
use super::*;
use crate::{
    loans::Address,
    rumors::{Decision, Trace},
    staging::{Capture, Input},
    turns::{Conversation, TurnRecord, Will},
};

/// The trusted coordinator selects a pending request, the creditor's own
/// journal and the corresponding slot in the fixed cast.
pub struct Opportunity<'a> {
    /// Actual captured request that opened the reply slot.
    pub request: &'a Capture,
    /// Private history of the prospective creditor.
    pub news: &'a Rumors,
    /// Ordinary input to the next turn, including competing wills.
    pub input: Input<'a>,
    /// Cast index of the prospective creditor.
    pub slot: usize,
}

/// Bound decision record, including acts other than a refusal.
#[derive(Clone)]
pub struct Reply {
    capture: Capture,
    pub(super) row: [u32; 28],
}

pub(super) fn checked(
    a: Address,
    speaker: Option<u32>,
    target: Option<u32>,
    slot: Option<&Will<'_>>,
) -> Checked<Address> {
    let actor = slot.ok_or(Error::Scope)?;
    if actor.person != a.observer || speaker != Some(a.evaluated) || target != Some(a.observer) {
        return Err(Error::Scope);
    }
    Ok(a)
}

// This local transport record deliberately excludes all dialogue fields
// irrelevant to a credit answer, including bystanders and hidden attributes.
pub(super) struct Answer {
    pub id: u64,
    pub at: u32,
    pub speaker: Option<u32>,
    pub target: Option<u32>,
    pub act: crate::scene::Act,
    pub due: Option<u32>,
    pub answered: Option<u64>,
}

impl From<&TurnRecord> for Answer {
    fn from(t: &TurnRecord) -> Self {
        Self {
            id: t.id,
            at: t.at,
            speaker: t.speaker,
            target: t.target,
            act: t.act,
            due: t.terms.map(|t| t.due),
            answered: t.in_reply_to,
        }
    }
}

pub(super) fn cite(row: &mut [u32; 28], d: Decision, t: Trace) -> Checked<()> {
    if d.receipt != t.id || t.owner != row[11] {
        return Err(Error::Scope);
    }
    row[15..22].copy_from_slice(&[
        d.receipt,
        t.fact as u32,
        (t.fact >> 32) as u32,
        d.before as u32,
        d.after as u32,
        t.at,
        d.delta as u32,
    ]);
    Ok(())
}

pub(super) fn record(
    turn: Answer,
    actor: Will<'_>,
    address: Address,
    request: (u32, u64),
) -> [u32; 28] {
    let mut row = [0; 28];
    row[..15].copy_from_slice(&[
        turn.at,
        turn.id as u32,
        (turn.id >> 32) as u32,
        turn.speaker.unwrap_or(NONE),
        turn.target.unwrap_or(NONE),
        turn.act as u32,
        turn.due.unwrap_or(0),
        actor.resources,
        actor.obligation,
        actor.social_cost,
        actor.recollection as u32,
        address.observer,
        address.evaluated,
        address.proposition as u32,
        (address.proposition >> 32) as u32,
    ]);
    row[22] = actor.trust as u32;
    row[23] = request.0;
    let reply = turn.answered.unwrap_or(u64::MAX);
    row[24..].copy_from_slice(&[
        request.1 as u32,
        (request.1 >> 32) as u32,
        reply as u32,
        (reply >> 32) as u32,
    ]);
    row
}

impl Reply {
    /// Resolve one real turn with the private trust value at the turn's
    /// second. Preserve the selected act even if the reply was interrupted.
    ///
    /// # Errors
    /// Returns scope, hearing, transport or projection failures. A failed
    /// transition preserves the original conversation.
    pub fn answer(
        gpu: &LocalGpu,
        conversation: &mut Conversation,
        o: Opportunity<'_>,
        block: u32,
    ) -> Checked<Self> {
        let request = o.request.turn();
        let address = checked(
            o.news.address(),
            request.speaker,
            request.target,
            o.input.wills.get(o.slot),
        )?;
        let reading = o.news.at(gpu, conversation.next_second(), block)?;
        let mut wills = o.input.wills.to_vec();
        wills[o.slot].trust = reading.judgment.revised.shown;
        let mut draft = conversation.clone();
        let input = Input {
            scope: o.input.scope,
            scene: o.input.scene,
            wills: &wills,
        };
        let capture = Capture::advance(gpu, &mut draft, input, block)?;
        let mut row = record(
            capture.turn().into(),
            wills[o.slot],
            address,
            (request.at, request.id),
        );
        if let Some(d) = reading.decision {
            let trace = o.news.trace(d.receipt).ok_or(Error::Scope)?;
            cite(&mut row, d, trace)?;
        }
        *conversation = draft;
        Ok(Self { capture, row })
    }

    /// Original result available to the authorized scene owner.
    #[must_use]
    pub fn turn(&self) -> &TurnRecord {
        self.capture.turn()
    }

    /// Immutable input to a later staging request.
    #[must_use]
    pub fn capture(&self) -> &Capture {
        &self.capture
    }

    /// Control with only the evidence reference removed. The original act
    /// and its context remain unchanged.
    #[must_use]
    pub fn without_citation(&self) -> Self {
        let mut result = self.clone();
        result.row[15] = 0;
        result
    }
}
