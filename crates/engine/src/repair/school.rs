//! A private demonstration and two supervised exercises after food work.
//! Retain both students' memories and the original cross-program receipts.
use super::*;
use crate::{
    biography::{Book, Change, Fact, Kind, Notice},
    clock::{Clock, Event},
    journal::Command,
    practice::{Action, Activity, Lesson, Window},
    recall::{Impression, Topic},
};

pub(super) fn attempt(id: u32, activity: Activity, from: u32, until: u32) -> Action {
    let window = Window {
        from,
        until,
        free_at: from,
        access: true,
    };
    Action {
        id,
        feedback: 8000,
        offer: practice::Offer { activity, window },
    }
}

pub(super) struct Enrollment {
    pub teacher: u32,
    pub students: [u32; 2],
    pub place: u32,
    pub at: u32,
}

impl Enrollment {
    fn demonstration(&self) -> Change {
        let event = Event {
            id: 1,
            actor: self.teacher,
            phase: 1,
            resource: 0,
            priority: 1,
            start: self.at.into(),
            due: self.at.into(),
        };
        let fact = Fact {
            event: 1,
            kind: Kind::Stay,
            place: self.place,
            actor: self.teacher,
            until: self.at + 1,
            target: None,
            organization: None,
            amount: None,
            cause: None,
        };
        let notices = self.students.map(|reader| Notice {
            event: 1,
            reader,
            fields: Notice::ACTOR,
            direct: true,
            fidelity: 8000,
        });
        Change {
            command: Command {
                until: event.due,
                events: vec![event],
            },
            facts: vec![fact],
            notices: notices.to_vec(),
        }
    }

    fn observe(&self, gpu: &LocalGpu, market: &Market, block: u32) -> Result<(Book, [Memory; 2])> {
        let base = Clock {
            now: 0,
            seed: market.schedule().clock().seed,
            cursor: 0,
            events: vec![],
        };
        let mut book = Book::start(gpu, base, 1, block).map_err(Error::Lesson)?;
        let mut memories = self.students.map(|id| Memory::new(&book, id));
        book.advance(gpu, self.demonstration(), block)
            .map_err(Error::Lesson)?;
        let event = Impression {
            event: 1,
            topic: Topic::Work,
            commitment: Some(practice::REPAIR),
            impact: 0,
        };
        for memory in &mut memories {
            memory
                .receive(gpu, &book, event, block)
                .map_err(Error::Memory)?;
        }
        Ok((book, memories))
    }

    pub(super) fn train(
        &self,
        gpu: &LocalGpu,
        market: &mut Market,
        feedback: u32,
        block: u32,
    ) -> Result<Class> {
        let before = market.clone();
        let (book, [first, second]) = self.observe(gpu, market, block)?;
        let mut lesson = Course {
            gpu,
            book,
            market,
            feedback,
            block,
        };
        let a = lesson.train(first, self.at + 1)?;
        let b = lesson.train(second, self.at + 21)?;
        Ok(Class {
            before,
            teacher: self.teacher,
            members: [a, b],
        })
    }
}

struct Course<'a> {
    gpu: &'a LocalGpu,
    book: Book,
    market: &'a mut Market,
    feedback: u32,
    block: u32,
}

impl Course<'_> {
    fn train(&mut self, memory: Memory, at: u32) -> Result<Member> {
        let actor = memory.recipient();
        let schedule = self.market.schedule();
        let profile = schedule
            .profiles
            .iter()
            .find(|p| p.actor == actor)
            .ok_or(BAD)?;
        let mut station = schedule.station();
        let mut practice = Practice::at_station(self.gpu, profile, station, &self.book, self.block)
            .map_err(Error::Device)?;
        let lesson = Lesson {
            book: &self.book,
            memory: &memory,
            episode: 1,
            understood: [4, 9],
        };
        practice
            .study(self.gpu, lesson, self.block)
            .map_err(Error::Device)?;
        let mut action = attempt(1, Activity::Train, at, at + 20);
        action.feedback = self.feedback;
        let drill = practice
            .execute(self.gpu, &mut station, action, self.block)
            .map_err(Error::Device)?;
        if !drill.correct || practice.credential() != Some((1, drill.end)) {
            return Err(BAD);
        }
        self.market
            .exercise(actor, at, station)
            .map_err(Error::Market)?;
        Ok(Member {
            actor,
            memory,
            practice,
            drill,
            drill_station: station,
        })
    }
}
