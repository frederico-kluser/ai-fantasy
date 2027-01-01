//! HCT1 framing and structural checks on the three device replies.
use super::*;
use crate::{
    journal::checksum,
    listeners::{Audience, Presence},
    scene::{Object, Tone, Topic},
};

pub(super) fn initial(s: SceneV1, cast: &[u32]) -> Checked<Vec<u32>> {
    if !(1..=8).contains(&cast.len()) {
        return Err(Error::Shape.into());
    }
    let mut words = vec![
        1,
        s.id,
        s.origin,
        s.step,
        s.tick,
        s.fact,
        s.seed as u32,
        (s.seed >> 32) as u32,
        cast.len() as u32,
        0,
    ];
    words.resize(CAST, NONE);
    words.extend_from_slice(cast);
    Ok(words)
}

pub(super) fn seal(state: &[u32]) -> Vec<u8> {
    let mut bytes = b"HCT1".to_vec();
    bytes.extend(state.iter().flat_map(|word| word.to_le_bytes()));
    bytes.extend(checksum(&bytes).to_le_bytes());
    bytes
}

pub(super) fn unseal(bytes: &[u8]) -> Checked<Vec<u32>> {
    let (data, tag) = bytes.split_last_chunk::<8>().ok_or(Reply)?;
    let words = data.strip_prefix(b"HCT1").ok_or(Reply)?;
    let (chunks, tail) = words.as_chunks::<4>();
    if !(CAST + 1..=CAST + 8).contains(&chunks.len())
        || !tail.is_empty()
        || checksum(data) != u64::from_le_bytes(*tag)
    {
        return Err(Reply);
    }
    let words: Vec<_> = chunks.iter().map(|&w| u32::from_le_bytes(w)).collect();
    if words[0] != 1 || words[8] as usize != words.len() - CAST {
        return Err(Reply);
    }
    Ok(words)
}

pub(super) fn pair(high: u32, low: u32) -> u64 {
    u64::from(high) << 32 | u64::from(low)
}

fn encode(w: Will<'_>, words: &mut Vec<u32>) {
    let mut terms = [NONE; 5];
    let (kind, target, about) = match w.intent {
        Intention::Wait => (0, NONE, NONE),
        Intention::Ask { listener, about } => (1, listener.unwrap_or(NONE), about),
        Intention::Tell { listener, about } => (2, listener.unwrap_or(NONE), about),
        Intention::Request {
            creditor,
            proposal: p,
        } => {
            terms = [p.account, p.good, p.quantity, p.amount, p.due];
            (3, creditor, NONE)
        }
        Intention::Silent => (4, NONE, NONE),
        Intention::Leave => (5, NONE, NONE),
    };
    words.extend([
        w.person,
        kind,
        target,
        about,
        w.urgency,
        w.volume as u32,
        u32::from(w.listening),
        w.resources,
        w.obligation,
        w.trust as u32,
        w.recollection as u32,
        w.social_cost,
    ]);
    words.extend(
        w.reaction
            .map_or([0, NONE, 0], |a| [a.at, a.resident, a.tone as u32]),
    );
    words.extend(terms);
}

pub(super) fn request(c: &Conversation, wills: &[Will<'_>]) -> Checked<Vec<u32>> {
    if wills.len() != c.cast().len() {
        return Err(Error::Shape.into());
    }
    let mut words = vec![1];
    words.extend_from_slice(&c.state);
    for &will in wills {
        if matches!(
            will.intent,
            Intention::Ask {
                listener: Some(NONE),
                ..
            } | Intention::Tell {
                listener: Some(NONE),
                ..
            }
        ) || will.reaction.is_some_and(|a| a.resident == NONE)
        {
            return Err(Error::Shape.into());
        }
        encode(will, &mut words);
    }
    Ok(words)
}

pub(super) type Channel = (u32, u32, Option<Draw>);

pub(super) fn channels(a: &Audience, people: &[Presence]) -> Checked<Vec<Channel>> {
    let mut channels = Vec::with_capacity(people.len());
    for p in people {
        let channel = match a.witness(p.person).ok_or(Reply)? {
            Hearing::Absent => 0,
            Hearing::Direct { .. } => 1,
            Hearing::Fragment { .. } => 2,
            _ => return Err(Reply),
        };
        channels.push((p.person, channel, a.draw(p.person)));
    }
    Ok(channels)
}

pub(super) fn confirm(input: &mut Vec<u32>, channels: &[Channel]) {
    input[0] = 2;
    input.push(channels.len() as u32);
    for &(person, channel, _) in channels {
        input.extend([person, channel]);
    }
}

pub(super) fn terms(words: &[u32]) -> Checked<Option<Terms>> {
    let &[
        creditor,
        debtor,
        account,
        good,
        quantity,
        amount,
        due,
        version,
    ] = words
    else {
        return Err(Reply);
    };
    if words == [NONE; 8] {
        return Ok(None);
    }
    if creditor == debtor || words[..4].contains(&NONE) || words[4..].contains(&0) {
        return Err(Reply);
    }
    Ok(Some(Terms {
        creditor,
        debtor,
        account,
        good,
        quantity,
        amount,
        due,
        version,
    }))
}

fn binding(terms: Terms, speaker: u32, target: Option<u32>) -> Checked<()> {
    let ids = (speaker, target.ok_or(Reply)?);
    if ids != (terms.creditor, terms.debtor) && ids != (terms.debtor, terms.creditor) {
        return Err(Reply);
    }
    Ok(())
}

pub(super) fn person(cast: &[u32], slot: u32) -> Checked<Option<u32>> {
    if slot == NONE {
        return Ok(None);
    }
    Ok(Some(*cast.get(slot as usize).ok_or(Reply)?))
}

fn diagnostic(code: u32) -> Checked<Reason> {
    match code {
        0 => Ok(Reason::Idle),
        1 => Ok(Reason::Selected),
        2 => Ok(Reason::Outbid),
        3 => Ok(Reason::Busy),
        4 => Ok(Reason::Departed),
        _ => Err(Reply),
    }
}

fn topic(c: &Conversation, d: &[u32], act: Act, terms: Option<Terms>) -> Checked<Topic> {
    match (act, terms, d[3]) {
        (Act::Ask | Act::Tell, None, i) if (i as usize) < c.cast().len() => {
            Ok(Topic::Person(i as u8))
        }
        (Act::Request | Act::Offer | Act::Accept | Act::Refuse | Act::Ask, Some(t), NONE) => {
            binding(
                t,
                person(c.cast(), d[0])?.ok_or(Reply)?,
                person(c.cast(), d[1])?,
            )?;
            Ok(Topic::Thing(t.good))
        }
        _ => Err(Reply),
    }
}

fn speech(c: &Conversation, d: &[u32], act: Act, terms: Option<Terms>) -> Checked<Option<Speech>> {
    let volume = Volume::from_id(d[6]).ok_or(Reply)?;
    let tone = Tone::from_id(d[4]).ok_or(Reply)?;
    if d[5] > 10_000 || (d[0] != NONE && d[0] == d[1]) {
        return Err(Reply);
    }
    if matches!(act, Act::Leave | Act::StaySilent) {
        if terms.is_some() || d[3] != NONE || (act == Act::Leave && d[0] == NONE) {
            return Err(Reply);
        }
        return Ok(None);
    }
    let author = u8::try_from(d[0]).map_err(|_| Reply)?;
    let targets = (d[1] != NONE).then(|| 1 << d[1]);
    let object = matches!(act, Act::Request | Act::Offer).then_some(Object::Money);
    Ok(Some(Speech {
        tick: c.state[4],
        fact: c.state[5],
        author,
        targets,
        act,
        tone,
        topic: topic(c, d, act, terms)?,
        intensity: d[5],
        volume,
        object,
    }))
}

pub(super) fn decode(c: &Conversation, draft: &[u32]) -> Checked<TurnRecord> {
    let (d, tail) = draft.split_first_chunk::<18>().ok_or(Reply)?;
    if tail.len() != c.cast().len() || !(1..=2).contains(&d[8]) || d[9] > 1 {
        return Err(Reply);
    }
    if d[7] != NONE && (d[7] != c.state[12] || d[0] != c.state[11] || d[1] != c.state[10]) {
        return Err(Reply);
    }
    let reasons = tail
        .iter()
        .map(|&i| diagnostic(i))
        .collect::<Checked<Vec<_>>>()?;
    for (i, &r) in reasons.iter().enumerate() {
        if (r == Reason::Selected) != (d[0] as usize == i) {
            return Err(Reply);
        }
    }
    let terms = terms(&d[10..])?;
    let act = Act::from_id(d[2]).ok_or(Reply)?;
    Ok(TurnRecord {
        id: pair(c.state[1], c.state[5]),
        at: c.at,
        duration: d[8],
        speaker: person(c.cast(), d[0])?,
        target: person(c.cast(), d[1])?,
        act,
        speech: speech(c, d, act, terms)?,
        in_reply_to: (d[7] != NONE).then_some(pair(c.state[1], d[7])),
        interrupted: d[9] == 1,
        terms,
        agreement: None,
        cast: c.cast().to_vec(),
        reasons,
        resume: 0,
        records: Vec::new(),
    })
}

fn direct(turn: &TurnRecord, s: Speech, r: &[u32]) -> Checked<Receipt> {
    let mentioned = match s.topic {
        Topic::Person(i) => turn.person(i),
        _ => None,
    };
    if r[3] != turn.act as u32 || r[4] != mentioned.unwrap_or(NONE) || Some(r[5]) != turn.speaker {
        return Err(Reply);
    }
    let terms = terms(&r[6..])?;
    let addressed = turn.target == Some(r[0]);
    if (addressed && terms != turn.terms) || (!addressed && terms.is_some()) {
        return Err(Reply);
    }
    let tone = Tone::from_id(r[2]).ok_or(Reply)?;
    Ok(Receipt {
        hearing: Hearing::Direct {
            tick: s.tick,
            fact: s.fact,
            tone: Some(tone),
        },
        speaker: turn.speaker,
        act: Some(turn.act),
        mentioned,
        terms,
    })
}

pub(super) fn receipt(turn: &TurnRecord, channel: Channel, r: &[u32]) -> Checked<Receipt> {
    let s = turn.speech.ok_or(Reply)?;
    if channel.0 != r[0] || (r[1] != 0 && r[1] != channel.1) {
        return Err(Reply);
    }
    if r[1] == 1 {
        return direct(turn, s, r);
    }
    if r[2..] != [NONE; 12] {
        return Err(Reply);
    }
    let hearing = match r[1] {
        0 => Hearing::Absent,
        2 => Hearing::Fragment {
            tick: s.tick,
            fact: s.fact,
        },
        _ => return Err(Reply),
    };
    Ok(Receipt {
        hearing,
        act: None,
        speaker: None,
        mentioned: None,
        terms: None,
    })
}
