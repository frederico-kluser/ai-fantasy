//! Aggregate integer observations for the private qualification reader.
use super::*;
use checks::Preview;
use hermeneutic_core::package::Transaction;

pub(super) fn journey(trip: PendingWalk, t: Ticket, midnight: usize, pending: usize) -> String {
    let mut out = String::new();
    writeln!(out, "trip id={} buyer={} seller={} destination={} start={} due={} outward={} returning={} price={} reserved={}",
        trip.key().id, t.buyer, t.seller, t.place, trip.departure(), trip.expected_arrival(),
        t.outward, t.returning, t.price, t.reserved).unwrap();
    writeln!(
        out,
        "handoff day={CUT} now={} difference={} midnight_bytes={midnight} pending_bytes={pending}",
        t.day, t.day
    )
    .unwrap();
    out
}

fn purchase(out: &mut String, name: &str, step: &str, day: &Day, actor: u32) {
    let r = audit::receipt(day, actor);
    let q = r.quote;
    let price = q.ticket.map_or(0, |t| t.price);
    let held = u32::from(r.book.custody.is_some());
    let delivered = u32::from(r.delivered);
    let retry = u32::from(q.decision == Decision::Retry);
    writeln!(out, "{name}_{step} day={} decision={} retry={retry} price={price} payment={} held={held} delivered={delivered} before={} after={} meals={} hunger={} remainder={} food={}",
        day.start / DAY + 1, q.decision as u32, r.payment, q.cash, r.cash, r.meals.count_ones(),
        r.hunger.points, r.hunger.remainder, r.book.food).unwrap();
}

fn totals(out: &mut String, name: &str, m: &Month, end: usize) {
    let receipts = m.accounts();
    let last = receipts.last().unwrap();
    let meals = receipts.iter().map(|r| r.meals).sum::<u64>();
    let paid = receipts.iter().map(|r| r.payments).sum::<u64>();
    let discarded = receipts.iter().map(|r| r.lost).sum::<u64>();
    let repairs = receipts.iter().map(|r| r.repairs).sum::<u32>();
    let delivered = receipts.iter().map(|r| r.delivered).sum::<u64>();
    let produced = receipts.iter().map(|r| r.produced).sum::<u64>();
    writeln!(out,"{name}_month days=30 produced={produced} meals={meals} lost={discarded} payments={paid} deliveries={delivered} repairs={repairs} cash={} workshop={} inputs={} food={} held={} debt={} rights={} end_bytes={end}",
        last.cash,last.closed.cash,last.closed.inputs,last.food,last.held,last.debt,last.rights).unwrap();
}

// The lesson opens a private journal and then records the demonstration.
// Its cursor is independent of the three daily production grants.
fn lesson(start: &Transaction<'_>, event: &Transaction<'_>) {
    let input: &[u8; 44] = start.input.try_into().unwrap();
    let output: &[u8; 36] = start.output.try_into().unwrap();
    let x: [u32; 11] = std::array::from_fn(|i| u32::from_le_bytes(input.as_chunks().0[i]));
    let y: [u32; 9] = std::array::from_fn(|i| u32::from_le_bytes(output.as_chunks().0[i]));
    assert_eq!(x, [14, 9, 0, 0, 0, 0, 98713, 0, 0, 0, 0]);
    assert_eq!(&y[..4], &[0, 0, 0, 0]);
    assert_eq!(y[8], 0);
    let first = Preview {
        seed: 98713,
        cursor: 0,
        next: y[4..8].try_into().unwrap(),
    };
    let next = checks::grant(event.input, event.output, Some(first)).unwrap();
    assert_eq!(next.cursor, 1);
}

// Timeline outputs carry the complete next draw. The next grant uses its
// first word. The separate presentation agenda must not advance this clock.
fn draws(out: &mut String, name: &str, rows: &[Transaction<'_>], m: &Month) {
    let timeline: Vec<_> = rows
        .iter()
        .filter(|r| (r.job, r.operation) == (4, 14))
        .collect();
    assert_eq!(timeline.len(), 92);
    lesson(timeline[3], timeline[4]);
    let mut previous = None;
    let work = m.days().iter().flat_map(|day| &day.work);
    let grants = timeline[..3].iter().chain(&timeline[5..]);
    for (row, shift) in grants.zip(work) {
        let p = checks::grant(row.input, row.output, previous).unwrap();
        let draw = u32::from_le_bytes(row.output[80..84].try_into().unwrap());
        assert_eq!(draw, shift.grant.unwrap().draw);
        previous = Some(p);
    }
    let Preview {
        seed,
        cursor,
        next: [a, b, c, d],
    } = previous.unwrap();
    let clock = m.guild().market().schedule().clock();
    assert_eq!((seed, cursor), (clock.seed, clock.cursor));
    assert_eq!(cursor, 90);
    writeln!(
        out,
        "{name}_draws cursor={cursor} pending={} a={a} b={b} c={c} d={d}",
        clock.events.len()
    )
    .unwrap();
}

pub(super) fn path(out: &mut String, image: &[u8], m: &Month, p: &Pathway, actor: u32) {
    let name = if m.days()[CUT].response == Response::Arrived {
        "arrival"
    } else {
        "blocked"
    };
    purchase(out, name, "purchase", &m.days()[CUT], actor);
    purchase(out, name, "next", &m.days()[CUT + 1], actor);
    totals(out, name, m, p.end.len());
    let rows = transactions(image, &p.end).unwrap();
    assert_eq!(rows.len(), 591);
    draws(out, name, &rows, m);
}
