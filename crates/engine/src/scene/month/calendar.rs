//! Check lengths and expose immutable copies of the device record.
//! The CPU neither schedules events nor infers choices from balances.
use super::*;

fn valid(ok: bool) -> Check<()> {
    if ok { Ok(()) } else { Err(Failure::Format) }
}
/// Owner's cash and liabilities at an atomic commit boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    /// Absolute simulated second.
    pub at: u32,
    /// Tenant and lender balances.
    pub balances: [u32; 2],
    /// Outstanding principal.
    pub debt: u32,
    /// Missed collection attempts so far.
    pub arrears: u32,
    /// Accepted transfers still pending.
    pub pending: u32,
}
impl Observation {
    fn read(r: &mut Reader<'_>) -> Check<Self> {
        let v = r.take(6)?;
        Ok(Self {
            at: v[0],
            balances: [v[1], v[2]],
            debt: v[3],
            arrears: v[4],
            pending: v[5],
        })
    }
}
/// The historical contract at a replay boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    /// Absolute simulated second.
    pub at: u32,
    /// Tenant and lender balances.
    pub balances: [u32; 2],
    /// Outstanding principal.
    pub debt: u32,
    /// Missed attempts.
    pub arrears: u32,
    /// Pending transfers.
    pub pending: u32,
    /// Amount actually transferred as aid.
    pub help: u32,
    /// Whether the tenant asked for help.
    pub asked: bool,
    /// Whether the other household agreed to help.
    pub accepted: bool,
    /// Invitation outcome, when known.
    pub consent: Option<bool>,
    /// Whether the scheduled meeting took place.
    pub met: bool,
    /// Number of completed days.
    pub days: u32,
    /// Number of confirmed batches.
    pub instants: u32,
    /// Count of successfully recorded ledger receipts, including refusals.
    pub receipts: u32,
}
impl Summary {
    fn read(v: &[u32]) -> Check<Self> {
        valid(v[8] <= 1 && v[9] <= 1 && v[10] <= 2 && v[11] <= 1)?;
        Ok(Self {
            at: v[1],
            balances: [v[2], v[3]],
            debt: v[4],
            arrears: v[5],
            pending: v[6],
            help: v[7],
            asked: v[8] == 1,
            accepted: v[9] == 1,
            consent: (v[10] < 2).then_some(v[10] == 1),
            met: v[11] == 1,
            days: v[12],
            instants: v[13],
            receipts: v[14],
        })
    }
}
/// One answered window in the historical day planner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersonalPlan {
    /// Participant in the foundation.
    pub resident: u32,
    /// Prior activity, transit, work, rest, meals, leisure and remaining time.
    pub seconds: [u32; 7],
    /// First instant of the window.
    pub from: u32,
    /// Selected event, absent for waiting.
    pub chosen: Option<u32>,
    /// Second option's event, if one exists and is not waiting.
    pub alternative: Option<u32>,
    /// Number of rejected offers.
    pub refused: usize,
}
fn event(id: u32) -> Option<u32> {
    (id < u32::MAX - 1).then_some(id)
}
impl PersonalPlan {
    fn read(body: &[u32]) -> Check<Self> {
        let mut r = Reader(body);
        let resident = r.word()?;
        let seconds = r.take(7)?.try_into().map_err(|_| Failure::Format)?;
        if resident == 0 {
            r.take(5)?;
            r.table(5)?;
        }
        valid(r.word()? == 1)?;
        let d = r.take(11)?;
        let refused = r.table(2)?.len() / 2;
        r.close()?;
        Ok(Self {
            resident,
            seconds,
            from: d[0],
            chosen: event(d[1]),
            alternative: event(d[6]),
            refused,
        })
    }
}
/// Verification draw of the historical month.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    /// Mapped value.
    pub outcome: u32,
    /// Raw accepted word.
    pub word: u32,
    /// Zero-based rejection attempt.
    pub attempt: u32,
}

#[derive(Clone)]
pub(super) struct Calendar {
    pub words: Words,
    pub deadline: Summary,
    pub current: Summary,
    pub views: Vec<Observation>,
    pub plans: Vec<PersonalPlan>,
    pub next: Option<Choice>,
    pub requests: Vec<Call>,
}
fn frame<'a>(src: &mut Reader<'a>, tag: u32) -> Check<(Summary, Reader<'a>)> {
    let h = src.take(22)?;
    valid(h[0] == tag)?;
    let info = Summary::read(h)?;
    let body = src.take((h[15] as usize).checked_sub(22).ok_or(Failure::Format)?)?;
    Ok((info, Reader(body)))
}
impl Calendar {
    pub(super) fn contract(&self, plan: Plan) -> Check<()> {
        let [flags, lo, hi, rent, wage] = plan.words();
        let reference = [lo, hi, rent, wage, flags & 1, flags >> 4];
        valid(self.words[16..22] == reference)?;
        bound(self.prefix().len(), 8192)?;
        if self.current.days == 30 {
            let p = self.prefix().len();
            valid(self.words[p + 16..p + 22] == reference)?;
        }
        Ok(())
    }
    pub(super) fn prefix(&self) -> &[u32] {
        &self.words[..self.words[15] as usize]
    }
    pub(super) fn read(words: Words) -> Check<Self> {
        let mut src = Reader(&words);
        let (first, mut half) = frame(&mut src, 1)?;
        valid(first.at == 1295999 && first.instants == 16 && first.days == 15)?;
        half.block()?;
        half.table(8)?;
        let mut result = Self {
            words: words.clone(),
            deadline: first,
            current: first,
            views: Vec::with_capacity(34),
            plans: Vec::with_capacity(61),
            next: None,
            requests: vec![],
        };
        result.entries(&mut half)?;
        half.close()?;
        if !src.0.is_empty() {
            let (end, body) = frame(&mut src, 2)?;
            valid(end.at == 2592000 && end.instants == 34 && end.days == 30)?;
            result.current = end;
            result.close(body)?;
        }
        src.close()?;
        Ok(result)
    }
    fn entries(&mut self, src: &mut Reader<'_>) -> Check<()> {
        while self.views.len() < self.current.instants as usize {
            let mut r = Reader(src.block()?);
            self.views.push(Observation::read(&mut r)?);
            r.table(2)?;
            r.table(4)?;
            let count = r.count()?;
            bound(count, 3)?;
            for _ in 0..count {
                self.plans.push(PersonalPlan::read(r.block()?)?);
            }
            r.table(8)?;
            r.close()?;
        }
        Ok(())
    }
    fn close(&mut self, mut src: Reader<'_>) -> Check<()> {
        self.entries(&mut src)?;
        let d = src.take(4)?;
        valid(d[0] == 4)?;
        self.next = Some(Choice {
            outcome: d[1],
            word: d[2],
            attempt: d[3],
        });
        let group = src.block()?;
        valid(group.len() == if self.current.met { 10 } else { 0 })?;
        record::read_draws(&mut src)?;
        record::read_draws(&mut src)?;
        let count = src.count()?;
        valid(count == if self.current.met { 2 } else { 0 })?;
        for _ in 0..count {
            self.requests.push(Call::new(Rule::Confer, src.block()?)?)
        }
        src.close()
    }
}
