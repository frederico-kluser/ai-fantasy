//! Fixed transport for Planning modes 3 and 4.
use super::*;

pub(super) fn pair(lo: u32, hi: u32) -> u64 {
    u64::from(lo) | (u64::from(hi) << 32)
}

fn append(words: &mut Vec<u32>, at: u64) {
    words.extend([at as u32, (at >> 32) as u32]);
}

pub(super) fn observation(result: WalkOutcome) -> (u32, u64) {
    match result {
        WalkOutcome::Arrived { at } => (1, at),
        WalkOutcome::Blocked { at } => (2, at),
        WalkOutcome::DoorLocked { at } => (3, at),
    }
}

fn header(mode: u32, request: PendingWalk, now: u64) -> Vec<u32> {
    let mut words = vec![mode];
    append(&mut words, request.departure());
    append(&mut words, request.expected_arrival());
    append(&mut words, now);
    words
}

impl WalkSession {
    pub(super) fn pause_request(&self, until: u64, stop: u64) -> Result<Call, Error> {
        let mut words = header(3, self.request, self.person.at());
        append(&mut words, until);
        append(&mut words, stop);
        Call::new(Rule::Planning, &words)
    }

    pub(super) fn report_request(&self, outcome: WalkOutcome) -> Result<Call, Error> {
        let mut words = header(4, self.request, self.person.at());
        for (tag, at) in [
            self.result.map_or((0, 0), observation),
            observation(outcome),
        ] {
            words.push(tag);
            append(&mut words, at);
        }
        Call::new(Rule::Planning, &words)
    }
}

pub(super) fn cut(words: &[u32]) -> Result<(Pause, u64, bool), Error> {
    let &[3, reason, lo, hi, changed @ 0..=1] = words else {
        return Err(Error::Reply);
    };
    let pause = match reason {
        0 => Pause::Horizon,
        1 => Pause::Condition,
        2 => Pause::AwaitingGame,
        _ => return Err(Error::Reply),
    };
    Ok((pause, pair(lo, hi), changed == 1))
}

pub(super) fn confirmation(words: &[u32]) -> Result<(u64, bool), Error> {
    let &[4, 1..=3, lo, hi, repeat @ 0..=1] = words else {
        return Err(Error::Reply);
    };
    Ok((pair(lo, hi), repeat == 1))
}

fn pause_echo(source: &[u32; 11], words: &[u32]) -> bool {
    let Ok((reason, at, changed)) = cut(words) else {
        return false;
    };
    let due = pair(source[3], source[4]);
    let now = pair(source[5], source[6]);
    let until = pair(source[7], source[8]);
    let stop = pair(source[9], source[10]);
    let bound = match reason {
        Pause::Horizon => until,
        Pause::Condition => stop,
        Pause::AwaitingGame => due,
    };
    at == bound && at >= now && at <= due && at <= until && at <= stop && changed == (at != now)
}

fn report_echo(source: &[u32; 13], words: &[u32]) -> bool {
    let Ok((_, repeated)) = confirmation(words) else {
        return false;
    };
    if source[10..] != words[1..4] {
        return false;
    }
    if repeated {
        source[7..10] == source[10..] && source[8..10] == source[5..7]
    } else {
        source[7..10] == [0, 0, 0]
    }
}

pub(crate) fn valid_reply(input: &[u32], values: &[u32]) -> bool {
    match input.first() {
        Some(3) => input.try_into().is_ok_and(|row| pause_echo(row, values)),
        Some(4) => input.try_into().is_ok_and(|row| report_echo(row, values)),
        _ => false,
    }
}
