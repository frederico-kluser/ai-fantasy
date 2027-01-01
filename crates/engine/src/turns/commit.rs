//! Bind the next continuation and immutable social agreement to this draft.
use super::wire::{Channel, pair, person, receipt, terms};
use super::*;

fn next_edge(c: &Conversation, turn: &TurnRecord, edge: &[u32]) -> Checked<()> {
    let to = person(c.cast(), edge[1])?.ok_or(Reply)?;
    let from = person(c.cast(), edge[0])?.ok_or(Reply)?;
    if Some(from) != turn.speaker || Some(to) != turn.target || edge[2] != c.state[5] {
        return Err(Reply);
    }
    let view = turn.witness(to).ok_or(Reply)?;
    if !matches!(view.hearing, Hearing::Direct { .. })
        || view.terms != terms(&edge[4..12])?
        || view.mentioned != person(c.cast(), edge[3])?
    {
        return Err(Reply);
    }
    match (turn.act, view.terms) {
        (Act::Request, Some(t)) if edge[12] == edge[2] && t.version == 1 => Ok(()),
        (Act::Offer, Some(t)) if edge[12] == c.state[22] => counter(c, t),
        (Act::Ask, None) if edge[12] == NONE && turn.in_reply_to.is_none() => Ok(()),
        _ => Err(Reply),
    }
}

fn counter(c: &Conversation, terms_now: Terms) -> Checked<()> {
    let mut prior = terms(&c.state[14..22])?.ok_or(Reply)?;
    prior.amount = terms_now.amount;
    if prior.version.checked_add(1) != Some(terms_now.version) {
        return Err(Reply);
    }
    prior.version = terms_now.version;
    if prior != terms_now {
        return Err(Reply);
    }
    Ok(())
}

fn agreement(c: &Conversation, record: &TurnRecord) -> Checked<Agreement> {
    let view = record.witness(record.target.ok_or(Reply)?).ok_or(Reply)?;
    let agreed = view.terms.ok_or(Reply)?;
    if record.act != Act::Accept || Some(agreed) != terms(&c.state[14..22])? {
        return Err(Reply);
    }
    let proposal = record.in_reply_to.ok_or(Reply)?;
    let origin = pair(c.state[1], c.state[22]);
    if origin > proposal || proposal >= record.id {
        return Err(Reply);
    }
    Ok(Agreement {
        origin,
        proposal,
        acceptance: record.id,
        at: record.at,
        terms: agreed,
    })
}

fn successor(c: &Conversation, turn: &TurnRecord, state: &[u32]) -> Checked<()> {
    let s = &c.state;
    if state[..4] != s[..4] || state[6..9] != s[6..9] || state[CAST..] != s[CAST..] {
        return Err(Reply);
    }
    if Some(state[4]) != s[4].checked_add(turn.duration) || Some(state[5]) != s[5].checked_add(1) {
        return Err(Reply);
    }
    if state[9] >= 1 << s[8] || state[9] & s[9] != s[9] {
        return Err(Reply);
    }
    let edge = &state[10..CAST];
    if edge == [NONE; 13] {
        return Ok(());
    }
    if edge == &s[10..CAST] {
        return turn.in_reply_to.is_none().then_some(()).ok_or(Reply);
    }
    next_edge(c, turn, edge)
}

pub(super) fn finish(
    c: &Conversation,
    mut record: TurnRecord,
    draft: &[u32],
    channels: &[Channel],
    reply: &[u32],
) -> Checked<(Conversation, TurnRecord)> {
    let mut tail = reply.strip_prefix(draft).ok_or(Reply)?;
    let state = tail.split_off(..c.state.len()).ok_or(Reply)?;
    let (&[at, resume, accepted], rows) = tail.split_first_chunk::<3>().ok_or(Reply)?;
    if at <= c.at || resume >= 1 << c.state[8] || accepted > 1 || rows.len() != 14 * channels.len()
    {
        return Err(Reply);
    }
    for (&channel, row) in channels.iter().zip(rows.as_chunks::<14>().0) {
        let view = receipt(&record, channel, row)?;
        record.records.push((channel.0, view, channel.2));
    }
    successor(c, &record, state)?;
    record.resume = resume;
    if accepted == 1 {
        record.agreement = Some(agreement(c, &record)?);
    }
    Ok((
        Conversation {
            state: state.to_vec(),
            at,
        },
        record,
    ))
}
