//! A private settlement report followed by disclosure of the work receipt.
//! The second witness hears the correction away from the creditor.
use super::*;
use hermeneutic_core::{
    Refusal,
    loans::{Address, Outcome},
    routines::{Purpose, Visit},
    rumors::{Observation, Reception, Report, Style, Version},
    society::SocietyError,
    turns::Intention,
};

const FIRST: u32 = 6 * DAY;
const LATER: u32 = 8 * DAY;
const SIX: [Presence; 4] = [person(1, 1), person(7, 3), person(3, 1), person(9, 1)];
const EIGHT: [Presence; 4] = [SIX[0], SIX[1], SIX[2], person(9, 3)];
const HEARD: Reception = Reception {
    trust: 6000,
    target: None,
};

// Transcode the two already resolved receipt types. Never infer a verdict
// from a wallet, recompute an expiry or substitute the retained-job command.
fn settlement(payment: Receipt) -> (u64, Version) {
    assert_eq!(payment.state.at, DUE);
    let version = match payment.outcome {
        Outcome::Settled => Version::Kept,
        Outcome::Deferred => Version::Missed,
        _ => panic!("missing payment decision"),
    };
    (payment.id.into(), version)
}

fn disclosure(visit: &Visit) -> (u64, Version) {
    let version = match (visit.purpose, visit.offer) {
        (Purpose::Work, Some(_)) => Version::Kept,
        (Purpose::Search, None) => Version::Explained,
        _ => panic!("unexpected shift receipt"),
    };
    (visit.resolution.event.id, version)
}

struct Telling {
    at: u32,
    people: &'static [Presence],
    style: Style,
}

const REPORT: Telling = Telling {
    at: FIRST,
    people: &SIX,
    style: Style::Quote,
};
const UPDATE: Telling = Telling {
    at: LATER,
    people: &EIGHT,
    style: Style::Correct,
};

impl Run<'_> {
    fn reader(&self, loan: &Contract, observer: u32) -> Rumors {
        let address = Address {
            observer,
            evaluated: loan.terms().debtor,
            proposition: loan.origin(),
        };
        Rumors::open(self.gpu, address, loan.terms().creditor, -2000, self.width).unwrap()
    }

    fn tell(
        &self,
        journal: &mut Rumors,
        event: (u64, Version),
        telling: Telling,
        archive: &mut Vec<u8>,
    ) -> Report {
        let Telling { at, people, style } = telling;
        let observation = Observation {
            at: at + 1,
            fact: event.0,
            occurrence: Some(journal.address().proposition),
            version: event.1,
            fidelity: 10000,
        };
        let id = journal.observe(self.gpu, observation, self.width).unwrap();
        let mut conversation = self.scene(at + 10, &[1, 7, 3]);
        let mut wills = [1, 7, 3].map(Will::idle);
        wills[0].intent = Intention::Tell {
            listener: Some(3),
            about: 7,
        };
        wills[0].urgency = 7200;
        let input = self.input(at + 10, people, &wills);
        let capture = Capture::advance(self.gpu, &mut conversation, input, self.width).unwrap();
        proof::talk(archive, capture.turn(), people);
        Report::speak(
            self.gpu,
            &capture,
            journal.memory(id).unwrap(),
            style,
            self.width,
        )
        .unwrap()
    }

    fn correction(&self, creditor: &mut Rumors, neighbor: &mut Rumors, report: &Report) {
        let correction = Reception {
            target: Some(1),
            ..HEARD
        };
        let before = creditor.save();
        let absent = creditor.hear(self.gpu, report, correction, self.width);
        assert_eq!(absent, Err(SocietyError::Refused(Refusal::Denied)));
        assert_eq!(creditor.save(), before);
        let id = neighbor
            .hear(self.gpu, report, correction, self.width)
            .unwrap();
        assert_eq!(neighbor.copy(id).unwrap().target, Some(1));
        assert_eq!(neighbor.trace(id).unwrap().style, Some(Style::Correct));
        assert_eq!(neighbor.state().origins, 1);
        assert_eq!(creditor.copy(2), None);
    }

    pub(super) fn news(
        &self,
        loan: &Contract,
        report: bool,
        archive: &mut Vec<u8>,
        receipts: (Receipt, Visit),
    ) -> Rumors {
        let mut creditor = self.reader(loan, 9);
        if report {
            let mut witness = self.reader(loan, 1);
            let mut neighbor = self.reader(loan, 3);
            let due = settlement(receipts.0);
            let first = self.tell(&mut witness, due, REPORT, archive);
            creditor.hear(self.gpu, &first, HEARD, self.width).unwrap();
            neighbor.hear(self.gpu, &first, HEARD, self.width).unwrap();
            assert_eq!(creditor.copy(1), neighbor.copy(1));
            let first_receipt = creditor.copy(1).unwrap();
            assert_eq!(first_receipt.speaker, Some(1));
            assert_eq!(first_receipt.at, FIRST + 10);
            assert_eq!(first_receipt.weight, 6400);
            let work = disclosure(&receipts.1);
            let later = self.tell(&mut witness, work, UPDATE, archive);
            self.correction(&mut creditor, &mut neighbor, &later);
            assert_eq!(creditor.state().accepted, Some(due.1));
            assert_eq!(neighbor.state().accepted, Some(work.1));
            assert_eq!(neighbor.copy(2).unwrap().at, LATER + 10);
            assert_eq!(creditor.copy(1), Some(first_receipt));
            assert_eq!(creditor.state().judgment.at, FIRST + 10);
            record(archive, &witness.save());
            record(archive, &neighbor.save());
        } else {
            assert_eq!(creditor.state().accepted, None);
            assert_eq!(creditor.state().judgment.revised.shown, -2000);
            assert_eq!(creditor.state().decision, None);
        }
        assert_eq!(creditor.copy(1).is_some(), report);
        record(archive, &creditor.save());
        creditor
    }
}
