//! HCS1 transport for the authorized packet and its presentation-only cache.
use super::*;
use crate::scene::{Act, Object, Tone, Topic, Volume};

const NONE: u32 = u32::MAX;
const SIZE: usize = 32;
const KEY: usize = 13;

fn key_fields(key: Key) -> [u32; KEY] {
    let Key {
        scope: Scope { branch, revision },
        fact,
        view,
    } = key;
    let (role, id) = match view.viewer {
        Viewer::Presenter => (0, NONE),
        Viewer::Witness(id) => (1, id),
    };
    [
        1,
        branch as u32,
        (branch >> 32) as u32,
        revision as u32,
        (revision >> 32) as u32,
        fact as u32,
        (fact >> 32) as u32,
        view.version,
        role,
        id,
        view.language as u32,
        view.style as u32,
        view.deadline,
    ]
}

fn channel(h: Hearing) -> [u32; 4] {
    match h {
        Hearing::Absent => [0, NONE, NONE, NONE],
        Hearing::Direct { fact, tick, tone } => [2, tick, fact, tone.map_or(NONE, |v| v as u32)],
        Hearing::Fragment { fact, tick } => [3, tick, fact, NONE],
        _ => [NONE; 4],
    }
}

fn line_fields(line: Line) -> [u32; 19] {
    let s = line.speech;
    let (kind, item) = match s.topic {
        Topic::Person(i) => (0, u32::from(i)),
        Topic::Thing(id) => (1, id),
        _ => (NONE, NONE),
    };
    let mut fields = [NONE; 19];
    fields[..15].copy_from_slice(&[
        1,
        s.tick,
        s.fact,
        u32::from(s.author),
        s.targets.map_or(NONE, u32::from),
        s.act as u32,
        s.tone as u32,
        kind,
        item,
        s.intensity,
        s.volume as u32,
        s.object.map_or(NONE, |v| v as u32),
        line.speaker,
        line.target.unwrap_or(NONE),
        line.mentioned.unwrap_or(NONE),
    ]);
    if let Some(v) = line.values {
        fields[15..].copy_from_slice(&[v.amount, v.quantity, v.due, v.version]);
        // An explicit all-sentinel tuple must never alias an omitted tuple.
        if v.version == NONE {
            fields[0] = NONE;
        }
    }
    if line.target == Some(NONE) || line.mentioned == Some(NONE) {
        fields[0] = NONE;
    }
    fields
}

fn envelope(key: Key, content: Content) -> [u32; SIZE] {
    let mut out = [NONE; SIZE];
    out[..KEY].copy_from_slice(&key_fields(key));
    match content {
        Content::Line(line) => out[KEY..].copy_from_slice(&line_fields(line)),
        Content::Heard(channel_data) => {
            let [kind, tick, fact, tone] = channel(channel_data);
            out[KEY..16].copy_from_slice(&[kind, tick, fact]);
            out[19] = tone;
        }
    }
    out
}

fn original(turn: &TurnRecord, speech: Speech) -> Result<Line, SocietyError> {
    let mentioned = match speech.topic {
        Topic::Person(i) => Some(turn.person(i).ok_or(Reply)?),
        _ => None,
    };
    let values = turn.terms.map(|t| Values {
        amount: t.amount,
        quantity: t.quantity,
        due: t.due,
        version: t.version,
    });
    Ok(Line {
        speech,
        speaker: turn.speaker.ok_or(Reply)?,
        target: turn.target,
        mentioned,
        values,
    })
}

pub(super) struct Projection {
    pub(super) key: Key,
    pub(super) voice: Option<Line>,
    pub(super) hearing: Hearing,
}

impl Projection {
    pub(super) fn new(turn: &TurnRecord, scope: Scope, view: View) -> Result<Self, SocietyError> {
        let key = Key {
            scope,
            fact: turn.id,
            view,
        };
        let hearing = match view.viewer {
            Viewer::Witness(id) => turn.witness(id).map_or(Hearing::Absent, |r| r.hearing),
            Viewer::Presenter => Hearing::Absent,
        };
        let voice = turn.speech.map(|s| original(turn, s)).transpose()?;
        Ok(Self {
            key,
            voice,
            hearing,
        })
    }

    pub(super) fn encode(&self) -> Vec<u32> {
        let mut words = vec![0];
        words.extend(key_fields(self.key));
        let mut empty = [NONE; 19];
        empty[0] = 0;
        words.extend(self.voice.map_or(empty, line_fields));
        words.extend(channel(self.hearing));
        words
    }

    pub(super) fn receive(&self, output: &[u32]) -> Result<Option<Packet>, SocietyError> {
        let key = self.key;
        if output.is_empty() {
            return match key.view.viewer {
                Viewer::Presenter if self.voice.is_none() => Ok(None),
                Viewer::Witness(_) if self.hearing == Hearing::Absent => Ok(None),
                _ => Err(Reply),
            };
        }
        let row: &[u32; SIZE] = output.try_into().map_err(|_| Reply)?;
        let content = match (row[13], key.view.viewer) {
            (1, Viewer::Presenter) => {
                let line = decode_line(row)?;
                if Some(line) != self.voice {
                    return Err(Reply);
                }
                Content::Line(line)
            }
            (2 | 3, Viewer::Witness(_)) => {
                let heard = decode_hearing(row)?;
                if heard != self.hearing {
                    return Err(Reply);
                }
                Content::Heard(heard)
            }
            _ => return Err(Reply),
        };
        // The round trip covers every reserved column, including absent IDs.
        if *row != envelope(key, content) {
            return Err(Reply);
        }
        Ok(Some(Packet { key, content }))
    }
}

fn decode_hearing(r: &[u32; SIZE]) -> Result<Hearing, SocietyError> {
    let (tick, fact) = (r[14], r[15]);
    match r[13] {
        2 => Ok(Hearing::Direct {
            tick,
            fact,
            tone: Some(Tone::from_id(r[19]).ok_or(Reply)?),
        }),
        3 => Ok(Hearing::Fragment { tick, fact }),
        _ => Err(Reply),
    }
}

fn slot(i: u32) -> Result<u8, SocietyError> {
    if i >= 8 {
        return Err(Reply);
    }
    Ok(i as u8)
}

fn decode_speech(r: &[u32; SIZE]) -> Result<Speech, SocietyError> {
    let topic = match r[20] {
        0 => Topic::Person(slot(r[21])?),
        1 => Topic::Thing(r[21]),
        _ => return Err(Reply),
    };
    let targets = if r[17] == NONE {
        None
    } else {
        Some(u8::try_from(r[17]).map_err(|_| Reply)?)
    };
    let object = if r[24] == NONE {
        None
    } else {
        Some(Object::from_id(r[24]).ok_or(Reply)?)
    };
    Ok(Speech {
        tick: r[14],
        fact: r[15],
        author: slot(r[16])?,
        targets,
        act: Act::from_id(r[18]).ok_or(Reply)?,
        tone: Tone::from_id(r[19]).ok_or(Reply)?,
        topic,
        intensity: r[22],
        volume: Volume::from_id(r[23]).ok_or(Reply)?,
        object,
    })
}

fn decode_line(r: &[u32; SIZE]) -> Result<Line, SocietyError> {
    let speech = decode_speech(r)?;
    let values = (r[31] != NONE).then_some(Values {
        amount: r[28],
        quantity: r[29],
        due: r[30],
        version: r[31],
    });
    Ok(Line {
        speech,
        speaker: r[25],
        target: (r[26] != NONE).then_some(r[26]),
        mentioned: (r[27] != NONE).then_some(r[27]),
        values,
    })
}

pub(super) fn request(p: &Packet, d: Delivery<'_>, log: &[Entry]) -> Vec<u32> {
    let mut words = vec![1];
    words.extend(envelope(p.key, p.content));
    if let Some(c) = d.candidate {
        words.extend(envelope(c.key, c.content));
        let bytes = c.label.as_bytes();
        let first = bytes.first().copied().unwrap_or_default();
        words.extend([d.received, 1, bytes.len().min(2) as u32, u32::from(first)]);
    } else {
        words.extend([NONE; SIZE]);
        words.extend([d.received, 0, 0, 0]);
    }
    words.push(log.len() as u32);
    for entry in log {
        words.extend(envelope(entry.packet.key, entry.packet.content));
        words.extend([entry.phrase as u32, entry.cause as u32]);
    }
    words
}

fn decision(p: &Packet, selected: u32, status: u32) -> Result<Entry, SocietyError> {
    let phrase = match selected {
        0 => Phrase::Ready,
        1 => Phrase::First,
        2 => Phrase::Second,
        3 => Phrase::Murmur,
        _ => return Err(Reply),
    };
    Ok(Entry {
        packet: *p,
        phrase,
        cause: reason(status)?,
        reused: false,
    })
}

fn reason(status: u32) -> Result<Cause, SocietyError> {
    let cause = match status {
        0 => Cause::Approved,
        1 => Cause::Missing,
        2 => Cause::Empty,
        3 => Cause::Invalid,
        4 => Cause::Late,
        5 => Cause::Crossed,
        6 => Cause::Partial,
        _ => return Err(Reply),
    };
    Ok(cause)
}

fn binding(e: Entry, request: &[u32]) -> Result<(), SocietyError> {
    let witness = matches!(e.packet.content, Content::Heard(_));
    if witness != (e.phrase == Phrase::Murmur) || (!witness && e.cause == Cause::Partial) {
        return Err(Reply);
    }
    let external = matches!(e.phrase, Phrase::First | Phrase::Second);
    if external != (e.cause == Cause::Approved) {
        return Err(Reply);
    }
    if external {
        let label = if e.phrase == Phrase::First { 65 } else { 66 };
        if request[1..33] != request[33..65]
            || request[65] > request[13]
            || request[66..69] != [1, 1, label]
        {
            return Err(Reply);
        }
    }
    Ok(())
}

pub(super) fn commit(
    p: &Packet,
    log: &mut Vec<Entry>,
    request: &[u32],
    reply: &[u32],
) -> Result<Entry, SocietyError> {
    let Some(&[slot, phrase, status]) = reply.strip_prefix(&envelope(p.key, p.content)) else {
        return Err(Reply);
    };
    let entry = decision(p, phrase, status)?;
    let index = slot as usize;
    if let Some(previous) = log.get(index) {
        if *previous != entry {
            return Err(Reply);
        }
        return Ok(Entry {
            reused: true,
            ..entry
        });
    }
    if index != log.len() || index >= 32 || log.iter().any(|old| old.packet.key == p.key) {
        return Err(Reply);
    }
    binding(entry, request)?;
    log.push(entry);
    Ok(entry)
}
