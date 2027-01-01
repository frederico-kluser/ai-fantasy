//! One employer receives every hiring. The alternate future uses another site.
use super::*;
use hermeneutic_core::{
    biography::{Change, Fact, Kind, Notice},
    clock::{Clock, Event},
    journal::Command,
    recall::{Experience, Impression, Retell},
};
use std::ops::RangeInclusive;

fn event(id: u32, actor: u32, day: u32) -> Event {
    let due = u64::from(day * DAY);
    Event {
        id: id.into(),
        actor,
        phase: 1,
        resource: 0,
        priority: 1,
        start: due,
        due,
    }
}

fn fact(e: Event, site: u32) -> Fact {
    let id = e.id as u32;
    Fact {
        event: id,
        kind: Kind::Hire,
        place: if matches!(id, 64 | 65) { site } else { 8 },
        until: e.due as u32 + 1,
        actor: e.actor,
        target: Some(7),
        organization: Some(55),
        amount: Some(240),
        cause: matches!(id, 64 | 65).then_some(id - 1),
    }
}

fn impression(id: u32) -> Experience {
    let (topic, impact) = match id {
        64 => (Topic::Debt, -9000),
        65 => (Topic::Debt, 1000),
        68 => (Topic::Meal, 100),
        _ => (Topic::Work, 0),
    };
    Experience::Receive(Impression {
        event: id,
        topic,
        commitment: None,
        impact,
    })
}

fn hires(ids: RangeInclusive<u32>, day: u32, site: u32) -> Change {
    let until = u64::from(day * DAY);
    let events: Vec<_> = ids.map(|id| event(id, 10 + id, day)).collect();
    let facts: Vec<_> = events.iter().copied().map(|e| fact(e, site)).collect();
    let notices = facts
        .iter()
        .map(|f| Notice {
            event: f.event,
            reader: 7,
            fields: Notice::ACTOR | Notice::TARGET,
            direct: true,
            fidelity: if f.event == 64 { 5010 } else { 10000 },
        })
        .collect();
    Change {
        command: Command { until, events },
        facts,
        notices,
    }
}

fn telling(day: u32, cause: u32) -> Change {
    let until = u64::from(day * DAY);
    let events = vec![event(cause, 7, day)];
    Change {
        command: Command { until, events },
        facts: vec![],
        notices: vec![],
    }
}

impl Proof<'_> {
    fn group(&self, life: &mut PersonalHistory, ids: RangeInclusive<u32>, day: u32, site: u32) {
        let experiences: Vec<_> = ids.clone().map(impression).collect();
        life.advance(self.gpu, hires(ids, day, site), &experiences, self.width)
            .unwrap();
    }

    pub(super) fn original(&self) -> PersonalHistory {
        let clock = Clock {
            now: 0,
            seed: 91,
            cursor: 0,
            events: vec![],
        };
        let mut life = PersonalHistory::start(self.gpu, clock, 1, 7, self.width).unwrap();
        for (group, day) in [
            (1..=16, 1),
            (17..=32, 3),
            (33..=48, 6),
            (49..=63, 9),
            (64..=64, 15),
        ] {
            self.group(&mut life, group, day, 42);
        }
        assert_eq!(self.debt(&life).rows[0].source, Some(74));
        self.group(&mut life, 65..=65, 16, 42);
        self.group(&mut life, 66..=68, 30, 42);
        let tell = Experience::Retell(Retell {
            episode: 64,
            cause: 69,
        });
        life.advance(self.gpu, telling(31, 69), &[tell], self.width)
            .unwrap();
        life
    }

    pub(super) fn alternative(&self, life: &mut PersonalHistory) {
        self.group(life, 65..=65, 16, 77);
    }

    pub(super) fn refuse(&self, life: &mut PersonalHistory) {
        let before = life.save().unwrap();
        let result = life.advance(
            self.gpu,
            hires(70..=70, 32, 42),
            &[impression(70)],
            self.width,
        );
        assert_eq!(result, Err(HistoryError::Book(Error::Capacity)));
        assert_eq!(life.save().unwrap(), before);
        let excess = life.advance(self.gpu, telling(32, 70), &[impression(70)], self.width);
        let denied = SocietyError::Refused(Refusal::Capacity);
        assert_eq!(
            excess,
            Err(HistoryError::Memory(MemoryError::Device(denied)))
        );
        assert_eq!(life.save().unwrap(), before);
    }

    pub(super) fn resume(&self, life: &mut PersonalHistory) {
        let tell = Experience::Retell(Retell {
            episode: 65,
            cause: 70,
        });
        life.advance(self.gpu, telling(32, 70), &[tell], self.width)
            .unwrap();
    }
}
