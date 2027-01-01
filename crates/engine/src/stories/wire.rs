//! Stable input columns. All receipt positions, including unoccupied slots,
//! are transported without temporal filtering on the host.
use super::*;
use crate::{
    loans::{Address, Receipt},
    rumors::{Receipt as Heard, Trace},
    turns::Terms,
};

pub(super) const PAY: usize = 24;
pub(super) const HIRE: usize = 280;
pub(super) const NEWS: usize = 728;
pub(super) const REPLY: usize = 952;
pub(super) const WORDS: usize = 1176;

pub(super) fn header(viewer: u32, q: Query, terms: Terms, origin: u64, a: Address) -> Vec<u32> {
    let mut w = vec![NONE; WORDS];
    w[..15].copy_from_slice(&[
        viewer,
        q.from,
        q.as_of,
        q.prefer as u32,
        terms.debtor,
        terms.creditor,
        NONE,
        terms.amount,
        terms.due,
        origin as u32,
        (origin >> 32) as u32,
        a.observer,
        a.evaluated,
        a.proposition as u32,
        (a.proposition >> 32) as u32,
    ]);
    w[20..23].fill(0);
    w[NEWS..REPLY].fill(0);
    w
}

pub(super) fn payments(w: &mut [u32], rows: &[Receipt]) -> Checked<()> {
    if rows.len() > 64 {
        return Err(Error::Capacity);
    }
    w[20] = rows.len() as u32;
    for (r, slot) in rows.iter().zip(w[PAY..HIRE].as_chunks_mut::<4>().0) {
        let s = r.state;
        *slot = [s.at, s.debt, s.due, s.paid_at.unwrap_or(NONE)];
    }
    Ok(())
}

pub(super) fn roles(w: &mut [u32], rows: &[biography::Row]) -> Checked<()> {
    if rows.len() > 64 {
        return Err(Error::Capacity);
    }
    w[21] = rows.len() as u32;
    for (r, slot) in rows.iter().zip(w[HIRE..NEWS].as_chunks_mut::<7>().0) {
        *slot = [
            r.kind as u32,
            r.at,
            r.until,
            r.place,
            r.actor.unwrap_or(NONE),
            r.target.unwrap_or(NONE),
            r.origin.map_or(NONE, |v| v.event),
        ];
    }
    Ok(())
}

pub(super) fn claim(r: Heard, t: Trace) -> [u32; 14] {
    let occurrence = t.occurrence.unwrap_or(u64::MAX);
    [
        r.id,
        r.at,
        r.speaker.unwrap_or(NONE),
        r.source.unwrap_or(NONE),
        r.version.map_or(0, |v| v as u32),
        r.target.unwrap_or(0),
        t.fact as u32,
        (t.fact >> 32) as u32,
        t.root.0,
        t.root.1 as u32,
        (t.root.1 >> 32) as u32,
        t.previous.map_or(NONE, |v| v.1),
        occurrence as u32,
        (occurrence >> 32) as u32,
    ]
}

fn social(w: &mut [u32], s: Sources<'_>) -> Checked<()> {
    if s.replies.len() > 8 {
        return Err(Error::Capacity);
    }
    w[22] = s.replies.len() as u32;
    for (i, slot) in w[NEWS..REPLY]
        .as_chunks_mut::<14>()
        .0
        .iter_mut()
        .enumerate()
    {
        let id = i as u32 + 1;
        if let Some(r) = s.news.copy(id) {
            *slot = claim(r, s.news.trace(id).ok_or(Error::Scope)?);
        }
    }
    for (r, slot) in s.replies.iter().zip(w[REPLY..].as_chunks_mut::<28>().0) {
        *slot = r.row;
    }
    Ok(())
}

pub(super) fn request(
    session: Session<'_>,
    q: Query,
    history: &[biography::Row],
) -> Checked<Vec<u32>> {
    let s = session.sources;
    let c = s.contract;
    let mut w = header(session.viewer, q, c.terms(), c.origin(), s.news.address());
    w[6] = c.state().delivered_at.unwrap_or(NONE);
    w[23] = c.sale().map_or(NONE, |v| v.1);
    if let Some(r) = s.routine {
        let profile = r.profile();
        w[15..20].copy_from_slice(&[
            profile.worker.id,
            profile.employer,
            profile.station.food.place,
            profile.employment.from,
            profile.employment.until,
        ]);
    }
    payments(&mut w, c.receipts())?;
    roles(&mut w, history)?;
    social(&mut w, s)?;
    Ok(w)
}
