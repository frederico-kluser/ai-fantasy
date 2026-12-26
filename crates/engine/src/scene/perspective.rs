//! Character-filtered traces. No request, full scene, draw table or
//! other participant's decision is retained by this type.
use super::{wire::Reader, *};

/// One listener's belief about a reported fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    /// The episode referred to.
    pub episode: u32,
    /// True for an accepted account, false for a disputed one.
    pub accepted: bool,
    /// Facts where this information was heard, in ID order.
    pub heard_at: Box<[u32]>,
}
/// One perceived event and only the details available to this witness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Perceived {
    /// Direct, fragment, seen or told, in native order.
    pub channel: u32,
    /// Attention cue, when present.
    pub attention: Option<u32>,
    /// Other participant involved in the cue, when present.
    pub partner: Option<u32>,
    /// Heard tone, potentially different from the speaker's intention.
    pub tone: Option<Tone>,
    /// Local fact ID.
    pub fact: u32,
    /// Logical time of the episode.
    pub tick: u32,
    /// Information heard by this witness alone.
    pub report: Option<Claim>,
}
/// One filtered step. Missing observations are never filled from the private log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    /// Logical tick at the start of this step.
    pub tick: u32,
    /// The participant's own eight turn fields, if eligible.
    pub turn: Option<[u32; 8]>,
    /// Their own selected act, reasons and finalists in native order.
    pub choice: Option<Box<[u32]>>,
    /// Their perception of the event, if any.
    pub perceived: Option<Perceived>,
}
/// A response safe to detach from the supervisor's private request.
/// Authorization of an observer ID remains the caller's responsibility.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Perspective {
    /// Observer ID.
    pub observer: u8,
    /// One filtered record per input.
    pub steps: Vec<Observation>,
}

fn flag(r: &mut Reader<'_>) -> Check<bool> {
    match r.word()? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Failure::Format),
    }
}
fn same(owner: u32, id: u8) -> Check<()> {
    if owner != u32::from(id) {
        return Err(Failure::Format);
    }
    Ok(())
}
fn present(value: u32) -> Option<u32> {
    (value != NONE).then_some(value)
}
fn report(r: &mut Reader<'_>) -> Check<Option<Claim>> {
    if !flag(r)? {
        return Ok(None);
    }
    let episode = r.word()?;
    let accepted = match r.word()? {
        1 => false,
        2 => true,
        _ => return Err(Failure::Format),
    };
    let ids = r.block()?;
    bound(ids.len(), 1024)?;
    Ok(Some(Claim {
        episode,
        accepted,
        heard_at: ids.into(),
    }))
}
fn perceive(r: &mut Reader<'_>, id: u8) -> Check<Option<Perceived>> {
    if !flag(r)? {
        return Ok(None);
    }
    let a = r.take(7)?;
    same(a[0], id)?;
    if a[1] > 3 {
        return Err(Failure::Format);
    }
    let tone = present(a[4])
        .map(|t| Tone::from_id(t).ok_or(Failure::Format))
        .transpose()?;
    Ok(Some(Perceived {
        channel: a[1],
        attention: present(a[2]),
        partner: present(a[3]),
        tone,
        fact: a[5],
        tick: a[6],
        report: report(r)?,
    }))
}
fn decide(r: &mut Reader<'_>, id: u8) -> Check<Option<Box<[u32]>>> {
    if !flag(r)? {
        return Ok(None);
    }
    let start = *r;
    same(r.take(39)?[0], id)?;
    let links = r.count()?;
    bound(links, 8)?;
    for _ in 0..links {
        r.take(4)?;
        bound(r.block()?.len(), 18)?;
    }
    let top = r.table(27)?;
    bound(top.len(), 5 * 27)?;
    if top.is_empty() {
        return Err(Failure::Format);
    }
    Ok(Some(start.prefix(*r)?.into()))
}

impl Observation {
    fn read(id: u8, body: &[u32]) -> Check<Self> {
        let mut r = Reader(body);
        let tick = r.word()?;
        let turn = if flag(&mut r)? {
            let row = r.take(8)?;
            same(row[0], id)?;
            Some(row.try_into().map_err(|_| Failure::Format)?)
        } else {
            None
        };
        let choice = decide(&mut r, id)?;
        let perceived = perceive(&mut r, id)?;
        r.close()?;
        Ok(Self {
            tick,
            turn,
            choice,
            perceived,
        })
    }
}
impl Perspective {
    pub(super) fn read(observer: u8, n: usize, body: &[u32]) -> Check<Self> {
        let mut r = Reader(body);
        if r.count()? != n || n == 0 || n > STEPS as usize {
            return Err(Failure::Format);
        }
        let mut steps = Vec::with_capacity(n);
        for _ in 0..n {
            steps.push(Observation::read(observer, r.block()?)?)
        }
        r.close()?;
        Ok(Self { observer, steps })
    }
}
impl Gpu {
    /// Replay the same new commands from a confirmed cut for up to eight
    /// observers in one allocation. Does not mutate the underlying scene.
    /// Pass only observer IDs the recipient is authorized to use.
    ///
    /// # Errors
    /// A script refusal, bad ID, missing output or broken shape returns no views.
    pub fn perspectives(
        &self,
        prior: &Session,
        steps: &[Input],
        observers: &[u8],
        block: u32,
    ) -> Check<Vec<Perspective>> {
        bound(observers.len(), Mode::Play.limit() as usize)?;
        let commands = run::commands(steps)?;
        let mut calls = Vec::with_capacity(observers.len());
        for &id in observers {
            let payload = run::payload(id.into(), &commands, prior.state().words())?;
            calls.push(Call::new(Rule::Witness, &payload)?);
        }
        let output = self.evaluate(&calls, block)?;
        let mut result = Vec::with_capacity(calls.len());
        for (i, &id) in observers.iter().enumerate() {
            let line = output.outcome(i).ok_or(Failure::Format)?;
            if let Some(reason) = line.refusal {
                return Err(Failure::Refused(reason));
            }
            let data = line.values().collect::<Vec<_>>();
            result.push(Perspective::read(id, commands.len(), &data)?)
        }
        Ok(result)
    }
}
