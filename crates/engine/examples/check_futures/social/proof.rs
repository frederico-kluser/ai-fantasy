//! Private comparison records. Each block starts with its little-endian
//! byte length. Rebuild using the public APIs before trusting any bytes.
use super::*;
use hermeneutic_core::{
    clock::{Clock, Event, Resolution},
    scene::dialogue::Hearing,
    turns::TurnRecord,
};

const NONE: u32 = u32::MAX;

pub(super) fn record(dst: &mut Vec<u8>, bytes: &[u8]) {
    dst.extend(u64::try_from(bytes.len()).unwrap().to_le_bytes());
    dst.extend(bytes);
}

pub(super) fn fields(dst: &mut Vec<u8>, words: &[u32]) {
    let bytes: Vec<_> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    record(dst, &bytes);
}

fn witness(dst: &mut Vec<u8>, turn: &TurnRecord, id: u32) {
    let receipt = turn.witness(id).unwrap();
    let channel = match receipt.hearing {
        Hearing::Absent => [0, NONE, NONE, NONE],
        Hearing::Direct { fact, tick, tone } => [1, fact, tick, tone.map_or(NONE, |t| t as u32)],
        Hearing::Fragment { fact, tick } => [2, fact, tick, NONE],
        _ => panic!("unexpected listener channel"),
    };
    let draw = turn.draw(id);
    let mut row = vec![
        id,
        receipt.speaker.unwrap_or(NONE),
        receipt.mentioned.unwrap_or(NONE),
    ];
    row.extend(channel);
    row.extend([
        receipt.act.map_or(NONE, |a| a as u32),
        u32::from(receipt.terms.is_some()),
        draw.map_or(0, |d| d.attempts),
        draw.map_or(0, |d| d.word),
    ]);
    fields(dst, &row);
}

pub(super) fn talk(dst: &mut Vec<u8>, turn: &TurnRecord, people: &[Presence]) {
    let voice = turn.speech.unwrap();
    record(dst, &turn.id.to_le_bytes());
    record(dst, &turn.in_reply_to.unwrap_or(u64::MAX).to_le_bytes());
    fields(
        dst,
        &[
            turn.at,
            turn.duration,
            turn.speaker.unwrap(),
            turn.target.unwrap(),
            turn.act as u32,
            voice.tone as u32,
            voice.volume as u32,
            voice.intensity,
            voice.tick,
            voice.fact,
        ],
    );
    if let Some(t) = turn.terms {
        fields(
            dst,
            &[
                t.account, t.creditor, t.debtor, t.good, t.quantity, t.amount, t.due, t.version,
            ],
        );
    }
    for p in people {
        witness(dst, turn, p.person);
    }
}

pub(super) fn resolution(dst: &mut Vec<u8>, grant: Resolution) {
    let e = grant.event;
    record(dst, &e.id.to_le_bytes());
    record(dst, &e.start.to_le_bytes());
    record(dst, &e.due.to_le_bytes());
    fields(
        dst,
        &[
            e.actor,
            e.phase,
            e.resource,
            e.priority,
            u32::from(grant.granted),
            grant.draw,
        ],
    );
}

pub(super) struct Purchase {
    pub archive: Vec<u8>,
    agenda: Clock,
}

impl Purchase {
    pub fn start() -> Self {
        let agenda = Clock {
            seed: 0x0316,
            now: (SALE + 40).into(),
            cursor: 0,
            events: Vec::new(),
        };
        Self {
            agenda,
            archive: vec![],
        }
    }

    pub fn grant(&mut self, run: &Run<'_>, event: Event) -> Resolution {
        self.agenda.events.push(event);
        let tick = run
            .gpu
            .advance_pages(&self.agenda, event.due, &[], run.width)
            .unwrap()
            .tick;
        let [grant] = tick.resolved.as_slice() else {
            panic!("one agenda event expected")
        };
        assert!(grant.granted);
        assert_eq!(grant.event, event);
        self.agenda = tick.clock;
        resolution(&mut self.archive, *grant);
        record(&mut self.archive, &self.agenda.cursor.to_le_bytes());
        fields(&mut self.archive, &tick.next);
        *grant
    }
}
