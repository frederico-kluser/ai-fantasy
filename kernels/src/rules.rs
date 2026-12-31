//! A lane consumes exactly one immutable request. Declared ranges are
//! checked before loops, always including the response capacity.
#[cfg(any(feature = "history", feature = "family"))]
#[path = "history/calendar.rs"]
pub(crate) mod calendar;
#[cfg(any(feature = "history", feature = "family"))]
#[path = "history/stages.rs"]
pub(crate) mod stages;
use crate::device::Row;
pub(crate) use hermeneutic_schema::rule::{Refusal as Fault, Rule};
pub(crate) type Check<T = ()> = Result<T, Fault>;
pub(crate) const NONE: u32 = u32::MAX;

pub(crate) fn require(test: bool, why: Fault) -> Check {
    if test { Ok(()) } else { Err(why) }
}

/// A framed campaign may be normalized into a read-only workspace span
/// before the ordinary interval parser runs. Public arguments never
/// contain offsets. Only the internal decoder can switch the source.
#[inline(always)]
fn parameter(r: Row, i: u32) -> u32 {
    #[cfg(feature = "interval")]
    if i >= r.mode.workspace() as u32 {
        return r.get(i);
    }
    r.arg(i)
}
#[cfg(feature = "interval")]
impl Call {
    pub fn interval_source(&self) -> crate::tape::Span {
        use hermeneutic_schema::batch::FENCE;
        crate::tape::Span::new(FENCE as u32 + self.at, self.end - self.at)
    }
    pub fn normalized(&mut self, src: crate::tape::Span) -> Check {
        use hermeneutic_schema::batch::{FENCE, Mode};
        let stop = (Mode::Interval.stride() - FENCE) as u32;
        require(
            self.r.mode == Mode::Interval && src.at >= Mode::Interval.workspace() as u32,
            Fault::Invalid,
        )?;
        require(src.at <= stop && src.n <= stop - src.at, Fault::Capacity)?;
        self.at = src.at;
        self.end = src.at + src.n;
        Ok(())
    }
}

/// A borrowed table in the immutable region. Field indices are fixed by
/// the operation and every counted row must have been present on admission.
#[derive(Clone, Copy)]
pub(crate) struct List {
    r: Row,
    start: u32,
    pub n: u32,
    width: u32,
}
impl List {
    #[cfg(feature = "social")]
    #[inline(never)]
    pub fn fields<const N: usize>(self, i: u32) -> [u32; N] {
        assert!(i < self.n && N <= self.width as usize);
        let pos = self.start + i * self.width;
        core::array::from_fn(|k| parameter(self.r, pos + k as u32))
    }
    #[cfg(any(
        feature = "entropy",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march"
    ))]
    pub fn selector(self, i: u32) -> [u32; 4] {
        assert!(i < self.n && self.width == 4);
        let pos = self.start + i * 4;
        core::array::from_fn(|k| parameter(self.r, pos + k as u32))
    }
    #[inline(never)]
    pub fn at(self, i: u32, field: u32) -> u32 {
        assert!(i < self.n && field < self.width);
        parameter(self.r, self.start + i * self.width + field)
    }
}

pub(crate) struct Call {
    r: Row,
    at: u32,
    end: u32,
    len: u32,
}

impl Call {
    /// Read only values initialized by this lane in its own response.
    #[cfg(feature = "history")]
    pub fn output(&self, i: u32) -> u32 {
        assert!(i < self.len);
        self.r.get(self.r.mode.status() as u32 + 2 + i)
    }

    /// Remove temporary labels before publishing a path. The transport
    /// requires zero padding even when the final response is shorter.
    #[cfg(feature = "history")]
    pub fn discard_prefix(&mut self, words: u32) {
        assert!(words <= self.len);
        let kept = self.len - words;
        for i in 0..kept {
            self.fill(i, self.output(words + i));
        }
        for i in kept..self.len {
            self.fill(i, 0);
        }
        self.len = kept;
    }

    #[cfg(any(feature = "cast", feature = "reunion", feature = "march"))]
    pub fn empty(&self) -> List {
        List {
            r: self.r,
            start: 2,
            n: 0,
            width: 4,
        }
    }

    #[cfg(any(
        feature = "entropy",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march"
    ))]
    pub fn reserve(&mut self, n: u32) -> Check<u32> {
        let at = self.len;
        require(n <= self.r.mode.values() as u32 - at, Fault::Capacity)?;
        self.len += n;
        Ok(at)
    }
    #[cfg(any(
        feature = "entropy",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "history"
    ))]
    pub fn fill(&self, i: u32, x: u32) {
        assert!(i < self.len);
        self.r.put(self.r.mode.status() as u32 + 2 + i, x);
    }
    #[cfg(any(
        feature = "budget",
        feature = "space",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "play"
    ))]
    pub fn team(&self) -> Row {
        self.r
    }
    /// Immutable parameters already consumed by a historical proposal.
    #[cfg(feature = "risk")]
    pub fn prefix(&self) -> List {
        List {
            r: self.r,
            start: 2,
            n: self.at - 2,
            width: 1,
        }
    }
    #[inline(never)]
    pub fn next(&mut self) -> Check<u32> {
        require(self.at < self.end, Fault::Invalid)?;
        self.at += 1;
        Ok(parameter(self.r, self.at - 1))
    }
    #[inline(never)]
    pub fn range(&mut self, lo: u32, hi: u32) -> Check<u32> {
        let v = self.next()?;
        require(v >= lo && v <= hi, Fault::Range)?;
        Ok(v)
    }
    #[inline(never)]
    pub fn table(&mut self, width: u32) -> Check<List> {
        let n = self.next()?;
        require(n <= (self.end - self.at) / width, Fault::Invalid)?;
        let list = List {
            r: self.r,
            start: self.at,
            width,
            n,
        };
        self.at += n * width;
        Ok(list)
    }
    #[inline(never)]
    pub fn put(&mut self, v: u32) -> Check {
        require(self.len < self.r.mode.values() as u32, Fault::Capacity)?;
        self.r.put(self.r.mode.status() as u32 + 2 + self.len, v);
        self.len += 1;
        Ok(())
    }
    #[cfg_attr(feature = "social", inline(never))]
    pub fn emit<const N: usize>(&mut self, values: [u32; N]) -> Check {
        for v in values {
            self.put(v)?
        }
        Ok(())
    }
    fn evaluate(&mut self, resolve: impl FnOnce(Rule, &mut Call) -> Check) -> Check {
        let n = self.r.arg(1);
        require(n <= self.r.mode.inputs() as u32 - 2, Fault::Invalid)?;
        self.end = 2 + n;
        let code = Rule::decode(self.r.arg(0)).ok_or(Fault::Unknown)?;
        resolve(code, self)?;
        require(self.at == self.end, Fault::Invalid)
    }
    fn publish(&self, result: Check) {
        let p = self.r.mode.status() as u32;
        if let Err(reason) = result {
            for j in 0..self.len {
                self.r.put(p + 2 + j, 0)
            }
            self.r.put(p, reason as u32);
            self.r.put(p + 1, 0);
        } else {
            self.r.put(p, 0);
            self.r.put(p + 1, self.len);
        }
    }
}

pub(crate) fn execute(r: Row, apply: impl FnOnce(Rule, &mut Call) -> Check) {
    let mut c = Call {
        r,
        at: 2,
        end: 2,
        len: 0,
    };
    let outcome = c.evaluate(apply);
    #[cfg(any(
        feature = "budget",
        feature = "space",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "play"
    ))]
    if r.team() {
        r.clear_workspace();
        if r.lane != 0 {
            return;
        }
    }
    c.publish(outcome);
}

/// Shared streaming encoder for canonical integer JSON.
#[cfg(any(
    feature = "settlement",
    feature = "credit",
    feature = "daily",
    feature = "disposition",
    feature = "plan"
))]
pub(crate) struct Encoder(pub u64);
#[cfg(any(
    feature = "settlement",
    feature = "credit",
    feature = "daily",
    feature = "disposition",
    feature = "plan"
))]
impl Encoder {
    pub fn byte(&mut self, b: u8) {
        self.0 = (self.0 ^ b as u64).wrapping_mul(0x100000001b3)
    }
    #[inline(never)]
    pub fn text(&mut self, text: &[u8]) {
        for &b in text {
            self.byte(b)
        }
    }
    #[inline(never)]
    pub fn number(&mut self, value: u32) {
        self.amount(u64::from(value))
    }
    #[inline(never)]
    pub fn amount(&mut self, mut value: u64) {
        let mut n = 1;
        while value / n >= 10 {
            n *= 10
        }
        while n > 0 {
            self.byte(b'0' + (value / n) as u8);
            value %= n;
            n /= 10
        }
    }
    #[inline(never)]
    pub fn field(&mut self, name: &[u8], n: u32) {
        self.text(name);
        self.number(n)
    }
}
