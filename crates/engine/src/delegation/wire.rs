//! HCS1 messages. Authority, time and scheduling are supplied by the device.
use super::*;
mod transition;
use crate::world_map::Itinerary;

pub(super) type Command = [u32; 10];
pub(super) fn command(code: u32, fields: &[u32]) -> Command {
    let mut words = [0; 10];
    words[0] = code;
    words[1..1 + fields.len()].copy_from_slice(fields);
    words
}

pub(super) fn split(v: u64) -> [u32; 2] {
    [v as u32, (v >> 32) as u32]
}
fn wide(w: &[u32], i: usize) -> u64 {
    u64::from(w[i]) | u64::from(w[i + 1]) << 32
}
fn narrow(v: u64) -> Checked<u32> {
    u32::try_from(v).map_err(|_| SocietyError::Refused(Refusal::Range))
}

pub(super) fn advance(until: u32, filter: Filter) -> Command {
    let (code, value) = match filter {
        Filter::None => (0, 0),
        Filter::First => (1, 0),
        Filter::Actor(actor) => (2, actor.into()),
        Filter::Event(id) => (3, id),
    };
    let [lo, hi] = split(value);
    command(1, &[until, code, lo, hi])
}

fn key_words(key: ActionKey) -> [u32; 6] {
    let [a, b] = split(key.branch);
    let [c, d] = split(key.revision);
    let [e, f] = split(key.id);
    [a, b, c, d, e, f]
}

pub(super) fn report(reply: WalkReply) -> Command {
    let (kind, at) = match reply.outcome {
        WalkOutcome::Arrived { at } => (1, at),
        WalkOutcome::Blocked { at } => (2, at),
        WalkOutcome::DoorLocked { at } => (3, at),
    };
    let mut input = command(2, &key_words(reply.key));
    input[7] = kind;
    input[8..].copy_from_slice(&split(at));
    input
}

pub(super) fn grants(trip: Resolution, local: Resolution) -> Checked<Command> {
    let [a, b] = split(trip.event.id);
    let [c, d] = split(local.event.id);
    Ok(command(
        6,
        &[
            trip.granted.into(),
            local.granted.into(),
            a,
            b,
            trip.event.actor,
            narrow(trip.event.due)?,
            c,
            d,
            local.event.actor,
        ],
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Still,
    Cut,
    Walk,
    Replay,
    Retry,
    Eat,
    Collect,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Frame(pub(super) [u32; 36]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Decision {
    pub frame: Frame,
    pub effect: Effect,
    pub until: u32,
    pub reason: Reason,
    pub operation: u32,
    pub event: Option<Event>,
}

pub(super) fn opening(o: Origin<'_>, grant: Event) -> Checked<Command> {
    let next = o
        .operation
        .checked_add(1)
        .ok_or(SocietyError::Refused(Refusal::Range))?;
    Ok(command(
        0,
        &[
            o.ledger.at(),
            grant.actor,
            narrow(grant.start)?,
            narrow(grant.due)?,
            o.pass.is_some().into(),
            o.pass.map_or(0, |r| r.actor),
            o.pass.map_or(0, |r| r.offer),
            o.ledger.receipt(o.operation).is_some().into(),
            o.ledger.receipt(next).is_some().into(),
        ],
    ))
}

impl Session<'_> {
    // Opening requires a nonzero pass ID. The fixed fields bind it across forks.
    pub(crate) fn has_access_pass(&self) -> bool {
        self.frame.0[16] != 0
    }
}

impl Frame {
    pub fn initial(o: Origin<'_>, trip: &Itinerary, actor: u32, grant: Event) -> Checked<Self> {
        let offer = o.ledger.offer();
        let mut f = [0; 36];
        let key = key_words(o.key);
        f[..6].copy_from_slice(&key);
        f[6..8].copy_from_slice(&key[2..4]);
        f[8..19].copy_from_slice(&[
            actor,
            trip.from,
            trip.to,
            narrow(trip.departure)?,
            narrow(trip.arrival)?,
            offer.seller,
            offer.id,
            o.order,
            o.pass.map_or(0, |r| r.id),
            o.pass.map_or(0, |r| r.until),
            o.control as u32,
        ]);
        f[21] = f[11];
        f[25] = f[9];
        f[27..31].copy_from_slice(&key[..4]);
        f[31] = o.operation;
        f[32] = o.objective;
        f[33..35].copy_from_slice(&split(grant.id));
        Ok(Self(f))
    }
    pub fn revision(self) -> u64 {
        wide(&self.0, 6)
    }
    pub fn at(self) -> u32 {
        self.0[21]
    }
    pub fn actor(self) -> u32 {
        self.0[8]
    }
    pub fn order(self) -> u32 {
        self.0[15]
    }
    pub fn local(self) -> u64 {
        wide(&self.0, 33)
    }
    pub fn objective(self) -> u32 {
        self.0[32]
    }
    pub fn key(self) -> ActionKey {
        ActionKey {
            branch: wide(&self.0, 0),
            revision: wide(&self.0, 2),
            id: wide(&self.0, 4),
        }
    }
    pub fn parent(self) -> Option<ActionKey> {
        let branch = wide(&self.0, 27);
        (branch != self.key().branch).then_some(ActionKey {
            branch,
            revision: wide(&self.0, 29),
            id: self.key().id,
        })
    }
    pub fn walk(self) -> Checked<PendingWalk> {
        let start = self.0[11];
        let duration = self.0[12].checked_sub(start).ok_or(Reply)?;
        PendingWalk::new(
            self.key(),
            self.actor(),
            self.0[10],
            start.into(),
            duration.into(),
        )
        .map_err(|_| Reply)
    }
    pub fn pending(self) -> Option<PendingWalk> {
        if self.0[18] == 1 && self.0[35] < 2 {
            self.walk().ok()
        } else {
            None
        }
    }
    pub fn finding(self) -> Checked<Finding> {
        match self.0[24] {
            1 => Ok(Finding::Collected),
            2 => Ok(Finding::Obstacle),
            3 => Ok(Finding::Door),
            4 => Ok(Finding::Expired),
            5 => Ok(Finding::Contested),
            _ => Err(Reply),
        }
    }
    pub fn place(self) -> u32 {
        self.0[25]
    }
    pub fn accepted(self) -> Checked<WalkReply> {
        let at = self.0[23].into();
        let outcome = match self.0[22] {
            1 => WalkOutcome::Arrived { at },
            2 => WalkOutcome::Blocked { at },
            3 => WalkOutcome::DoorLocked { at },
            _ => return Err(Reply),
        };
        let reply = WalkReply {
            key: self.key(),
            outcome,
        };
        self.walk()?.correlate(reply).map_err(|_| Reply)?;
        Ok(reply)
    }
    pub fn request(self, clock: &Clock, input: Command) -> Vec<u32> {
        let mut words = self.0.to_vec();
        words.extend(input);
        words.extend(clock.words(clock.now));
        words
    }
    pub fn submit(
        self,
        gpu: &LocalGpu,
        clock: &Clock,
        input: Command,
        block: u32,
    ) -> Checked<Decision> {
        let words = self.request(clock, input);
        let output = gpu.resolve(Program::Delegation, &words, block)?;
        decode(self, input, &output)
    }
    pub fn observe(
        self,
        gpu: &LocalGpu,
        clock: &Clock,
        input: Command,
        block: u32,
    ) -> Checked<Observation> {
        let words = self.request(clock, input);
        let output = gpu.resolve(Program::Delegation, &words, block)?;
        projection(self, &output)
    }
}

pub(super) fn projection(f: Frame, w: &[u32]) -> Checked<Observation> {
    let Some(&[7, at, present, id]) = w.strip_prefix(&f.0) else {
        return Err(Reply);
    };
    if at != f.at() {
        return Err(Reply);
    }
    let person = match (present, id) {
        (0, 0) => None,
        (1, id) if id == f.actor() => Some(id),
        _ => return Err(Reply),
    };
    Ok(Observation { at, person })
}

fn effect(cmd: u32, code: u32) -> Checked<Effect> {
    match (cmd, code) {
        (0 | 1 | 3 | 4, 0) => Ok(Effect::Still),
        (1, 1) => Ok(Effect::Cut),
        (1 | 2, 2) => Ok(Effect::Walk),
        (2, 3) => Ok(Effect::Replay),
        (5, 4) => Ok(Effect::Retry),
        (5, 5) => Ok(Effect::Eat),
        (6, 6) => Ok(Effect::Collect),
        _ => Err(Reply),
    }
}

fn reason(tag: u32) -> Checked<Reason> {
    match tag {
        0 => Ok(Reason::Horizon),
        1 => Ok(Reason::Condition),
        2 => Ok(Reason::Awaiting),
        3 => Ok(Reason::Resolved),
        _ => Err(Reply),
    }
}

fn fixed(old: Frame, f: Frame) -> Checked<()> {
    let (a, b) = (old.0, f.0);
    if a[4..6] != b[4..6] || a[8..19] != b[8..19] || a[31..35] != b[31..35] {
        return Err(Reply);
    }
    if f.at() < old.at() || f.revision() < old.revision() || b[35] > 3 {
        return Err(Reply);
    }
    Ok(())
}

fn binding(old: Frame, input: Command, f: Frame) -> Checked<()> {
    fixed(old, f)?;
    if input[0] == 4 {
        if f.key().branch != wide(&input, 1) || f.parent() != Some(old.key()) {
            return Err(Reply);
        }
    } else if old.key() != f.key() || old.0[27..31] != f.0[27..31] {
        return Err(Reply);
    }
    if input[0] == 2 && report(f.accepted()?) != input {
        return Err(Reply);
    }
    f.walk()?;
    Ok(())
}

fn referenced(f: Frame, kind: Effect, r: &[u32; 8]) -> bool {
    match kind {
        Effect::Walk => {
            wide(r, 0) == f.key().id
                && r[3] == 5
                && [0, f.0[14]].contains(&r[4])
                && r[6..] == [f.0[11], f.at()]
        }
        Effect::Collect => {
            r[..2] == [1, f.objective()] && r[3..5] == [0, 0] && r[6..] == [f.at(), f.0[26]]
        }
        _ => false,
    }
}

fn event(f: Frame, kind: Effect, w: &[u32]) -> Checked<Option<Event>> {
    if w.is_empty() && !matches!(kind, Effect::Walk | Effect::Collect) {
        return Ok(None);
    }
    let r: &[u32; 8] = w.try_into().map_err(|_| Reply)?;
    let id = wide(r, 0);
    if r[2] != f.actor() || r[5] != 0 || r[6] >= r[7] {
        return Err(Reply);
    }
    if !referenced(f, kind, r) {
        return Err(Reply);
    }
    Ok(Some(Event {
        id,
        actor: r[2],
        phase: r[3],
        resource: r[4],
        priority: 0,
        start: r[6].into(),
        due: r[7].into(),
    }))
}

pub(super) fn decode(old: Frame, input: Command, output: &[u32]) -> Checked<Decision> {
    let (&state, tail) = output.split_first_chunk::<36>().ok_or(Reply)?;
    let (&[code, until, why, operation], tail) = tail.split_first_chunk::<4>().ok_or(Reply)?;
    let frame = Frame(state);
    let effect = effect(input[0], code)?;
    binding(old, input, frame)?;
    let d = Decision {
        frame,
        effect,
        until,
        reason: reason(why)?,
        operation,
        event: event(frame, effect, tail)?,
    };
    transition::check(old, input, d)?;
    Ok(d)
}
