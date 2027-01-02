//! Guarded scalar programs. Each row is independent and retains input order.
use crate::{Error, LocalGpu, Refusal};

/// Reviewed device operation. A row belongs to exactly one program.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Program {
    /// Agenda with up to four pages of competing events.
    Agenda = 1,
    /// Evaluate a repair, subsequent defects and personal evidence.
    Quality = 26,
    /// Commercial encounters, relays and private corrections in the village.
    Bulletins = 25,
    /// Training, local repair offers and retrospective specialization.
    Repair = 24,
    /// Opening and closing books for the daily market of the authored homes.
    Households = 23,
    /// Private repair training and material use in a serial workshop.
    Practice = 22,
    /// Screen one opening for the whole settlement before wages and production.
    Shifts = 21,
    /// Configure the authored reference settlement and preview competing needs.
    Parameters = 18,
    /// Populate an imported village within its fixed permissions.
    Authored = 17,
    /// Directed visits to a staffed local counter and back home.
    Services = 19,
    /// Local client permissions and scoped physical notices.
    Session = 20,
    /// Replay daily household histories from a confirmed employment fork.
    Futures = 16,
    /// Discover conflicts through authorized evidence at a historical cut.
    Stories = 14,
    /// Delegated physical steps and branch-bound replies.
    Delegation = 13,
    /// Retransmissions, competing witnesses and private corrections.
    Rumors = 12,
    /// Private price expectations and negotiation outcomes.
    Prices = 9,
    /// Delivery-backed credit, repayment and private assessments.
    Loans = 11,
    /// Scoped staging and detached presentation receipts.
    Staging = 15,
    /// Reservation, payment, custody, pickup and consumption.
    Pickup = 8,
    /// Independent turn proposals, hearing and delayed answers.
    Turns = 10,
    /// Directed travel, deadline-aware plans and execution permits.
    Goals = 7,
    /// Private appraisals, recovery and self-control formation.
    Appraisal = 6,
    /// Private episodic recall at a knowledge cut.
    Recall = 5,
    /// Household links, job intervals and visits.
    Routines = 4,
    /// Local acoustic neighborhoods and witness projections.
    Listeners = 3,
    /// Branch-scoped fact references and authorized recall.
    Biography = 2,
}

/// No partial result is published on failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SocietyError {
    /// Supervisor, device availability or input shape failure.
    Transport(Error),
    /// The device refused this entire row.
    Refused(Refusal),
    /// The reply does not conform to the selected program.
    Reply,
}

impl From<Error> for SocietyError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}

/// Words returned by the device or its typed refusal for this row.
pub type Row = Result<Vec<u32>, Refusal>;

impl LocalGpu {
    /// Submit a single row through the same guarded transport as a batch.
    ///
    /// # Errors
    /// Preserves device refusals and fails on invalid geometry, unavailable
    /// backend or a damaged response.
    pub fn resolve(
        &self,
        program: Program,
        words: &[u32],
        block: u32,
    ) -> Result<Vec<u32>, SocietyError> {
        if words.len() > 1517 {
            return Err(Error::Shape.into());
        }
        let mut batch = self.society(program, &[words.to_vec()], block)?;
        if batch.len() != 1 {
            return Err(SocietyError::Reply);
        }
        batch.remove(0).map_err(SocietyError::Refused)
    }
}
