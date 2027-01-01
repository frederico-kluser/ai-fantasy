//! Bind device results to the issuing revision and the appropriate packet
//! layout. A malformed response must not reach agenda or accounting.
use super::*;

fn idle(old: Frame, input: Command, d: Decision) -> bool {
    let f = d.frame;
    if d.until != 0 || d.operation != 0 {
        return false;
    }
    match input[0] {
        0 | 1 => f == old,
        2 => f == old && f.0[35] >= 2,
        3 => f.0[19..21] == input[3..5] && f.0[21..] == old.0[21..],
        4 => {
            f.key().revision == f.revision() && f.0[19..27] == old.0[19..27] && f.0[35] == old.0[35]
        }
        _ => false,
    }
}

fn cut(old: Frame, d: Decision) -> bool {
    let f = d.frame;
    if d.operation != 0 || f.0[22..35] != old.0[22..35] {
        return false;
    }
    match (d.reason, f.0[35]) {
        (Reason::Awaiting, 1) => d.until.checked_add(1) == Some(f.at()),
        (Reason::Horizon | Reason::Condition, 0) => d.until == f.at(),
        _ => false,
    }
}

fn walk(old: Frame, d: Decision) -> bool {
    let f = d.frame;
    d.until == f.at()
        && d.operation == 0
        && f.0[23] == d.until
        && f.accepted().is_ok()
        && old.0[24..] == f.0[24..]
}

fn collection(old: Frame, d: Decision) -> bool {
    let f = d.frame;
    d.until == f.at()
        && d.operation == f.0[31]
        && old.0[..24] == f.0[..24]
        && f.0[35] == 2
        && f.finding().is_ok()
        && f.0[9..11].contains(&f.place())
}

fn follow(old: Frame, d: Decision) -> bool {
    let f = d.frame;
    d.until == f.at()
        && d.until == f.0[26]
        && f.0[31].checked_add(1) == Some(d.operation)
        && old.0[22..35] == f.0[22..35]
        && f.0[35] == 3
}

fn envelope(old: Frame, d: Decision) -> bool {
    let phase = old.0[35];
    match d.effect {
        Effect::Still => phase < 2 && matches!(d.reason, Reason::Horizon | Reason::Awaiting),
        Effect::Cut => phase == 0,
        Effect::Walk | Effect::Collect => phase < 2 && d.reason == Reason::Resolved,
        Effect::Replay => phase >= 2 && d.reason == Reason::Resolved,
        Effect::Retry | Effect::Eat => phase == 2 && d.reason == Reason::Resolved,
    }
}

pub(super) fn check(old: Frame, input: Command, d: Decision) -> Checked<()> {
    if !envelope(old, d) {
        return Err(Reply);
    }
    let revised = !matches!(d.effect, Effect::Collect) && d.frame != old;
    let rev = old.revision().checked_add(u64::from(revised));
    if rev != Some(d.frame.revision()) {
        return Err(Reply);
    }
    if input[0] != 3 && old.0[19..21] != d.frame.0[19..21] {
        return Err(Reply);
    }
    let valid = match d.effect {
        Effect::Still | Effect::Replay => idle(old, input, d),
        Effect::Cut => cut(old, d),
        Effect::Walk => walk(old, d),
        Effect::Collect => collection(old, d),
        Effect::Retry | Effect::Eat => follow(old, d),
    };
    if !valid {
        return Err(Reply);
    }
    Ok(())
}
