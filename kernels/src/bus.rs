//! The controller runs on the GPU. Lane zero assembles a new command.
//! Its team copies long spans after all the sources have been finalized.
use crate::{
    device::Row,
    rules::{Check, Fault, Rule, require},
    tape::{Span, Tape},
    vars::*,
};
use hermeneutic_schema::batch::{CANARY, DONE, FENCE, Mode};

#[derive(Clone, Copy)]
pub(crate) struct Script(pub Row);
const GUARD: u32 = u32::from_ne_bytes([CANARY; 4]);
fn receipt_at(mode: Mode) -> u32 {
    CHILD + mode.header() as u32
}
fn limit(mode: Mode) -> u32 {
    CHILD + (mode.stride() - FENCE) as u32
}
impl Script {
    pub fn v(self, field: u32) -> u32 {
        self.0.get(HEAP + field)
    }
    pub fn set(self, field: u32, value: u32) {
        self.0.put(HEAP + field, value)
    }
    pub fn keep(self, field: u32, src: Span) {
        self.set(field, src.at);
        self.set(field + 1, src.n)
    }
    pub fn section(self, field: u32) -> Span {
        Span::new(self.v(field), self.v(field + 1))
    }
    pub fn reserve(self, base: u32, len: u32) -> Tape {
        Span::new(base, len).read(self.0)
    }
    pub fn save(self, key: u32, start: u32, src: Span) -> Check {
        let mut w = self.reserve(start, PAGE);
        w.copy(src)?;
        self.keep(key, w.since(start));
        Ok(())
    }
    pub fn command(self, rule: Rule) -> Tape {
        self.0.put(INNER, rule as u32);
        self.reserve(INNER + 2, rule.mode().inputs() as u32 - 2)
    }
    pub fn issue(self, c: Tape) -> Check {
        let id = Rule::decode(self.0.get(INNER)).ok_or(Fault::Unknown)?;
        self.0.put(INNER + 1, c.at - INNER - 2);
        self.0.put(HEADER, id.mode() as u32);
        Ok(())
    }
    #[inline(never)]
    pub fn transfer(self, c: &mut Tape, src: Span) -> Check {
        if src.n < 48 {
            return c.copy(src);
        }
        let index = self.v(MOVES);
        require(index < MOVELIM, Fault::Capacity)?;
        let dest = c.room(src.n)?;
        // Deferred copies target only the next input. No input word
        // can be its source or overlap a previous outstanding copy.
        assert!(dest >= INNER + 2 && c.at <= ACK);
        assert!(src.at + src.n <= INNER || src.at >= RESULT);
        let at = SHIFTS + 3 * index;
        self.0.put(at, src.at);
        self.0.put(at + 1, dest);
        self.0.put(at + 2, src.n);
        self.set(MOVES, index + 1);
        Ok(())
    }
    pub fn dispatch(self) {
        let r = self.0;
        for k in 0..self.v(MOVES) {
            let at = SHIFTS + 3 * k;
            let (from, to, n) = (r.get(at), r.get(at + 1), r.get(at + 2));
            let mut j = r.lane;
            while j < n {
                r.put(to + j, r.get(from + j));
                j += r.width
            }
        }
        #[cfg(feature = "play")]
        if r.mode == Mode::Play {
            self.interleave();
        }
        // The previous output may be a source for the next request.
        // All lanes must finish those reads before recycling its storage.
        r.sync();
        let mode = Mode::from_tag(r.get(HEADER)).expect("reviewed internal request");
        let end = limit(mode);
        let mut j = receipt_at(mode) + r.lane;
        while j < end {
            r.put(j, 0);
            j += r.width
        }
        if r.lane < FENCE as u32 {
            r.put(CHILD + r.lane, GUARD);
            r.put(end + r.lane, GUARD)
        }
    }
    fn receipt(self, mode: Mode) -> Check<Tape> {
        let end = limit(mode);
        let ack = receipt_at(mode);
        let r = self.0;
        require(r.get(ack) == DONE, Fault::Conflict)?;
        require(r.get(ack + 1) == (r.index << 16 | r.width), Fault::Conflict)?;
        for j in 0..FENCE as u32 {
            require(
                r.get(CHILD + j) == GUARD && r.get(end + j) == GUARD,
                Fault::Conflict,
            )?
        }
        let (status, len) = (r.get(ack + 2), r.get(ack + 3));
        require(len <= mode.values() as u32, Fault::Capacity)?;
        require(mode as u32 == r.get(HEADER), Fault::Conflict)?;
        if status != 0 {
            return Err(Fault::decode(status).unwrap_or(Fault::Invalid));
        }
        Ok(self.reserve(ack + 4, len))
    }
    pub fn accept(self) -> Check<(Rule, Tape)> {
        let rule = Rule::decode(self.0.get(INNER)).ok_or(Fault::Unknown)?;
        let view = self.receipt(rule.mode())?;
        Ok((rule, view))
    }
    pub fn out(self) -> Tape {
        Tape {
            r: self.0,
            at: self.v(OUT),
            end: HEAP,
        }
    }
    pub fn finish(self, code: u32) {
        let r = self.0;
        if code != 0 {
            let mut j = OUTPUT + r.lane;
            while j < HEAP {
                r.put(j, 0);
                j += r.width
            }
        }
        r.clear_workspace();
        r.complete()
    }
    fn report(self, result: Check) {
        if let Err(code) = result {
            self.0.put(STATUS, code as u32);
            self.0.put(STATUS + 1, 0);
            self.0.put(HEADER, 0)
        }
    }
}

pub(crate) fn process(r: Row, advance: impl FnOnce(Script, u32) -> Check) {
    let prior = r.get(HEADER);
    if prior == DONE {
        return;
    }
    r.sync();
    let s = Script(r);
    if r.lane == 0 {
        s.report(advance(s, prior))
    }
    r.sync();
    if r.get(HEADER) == 0 {
        s.finish(r.get(STATUS))
    } else {
        s.dispatch()
    }
}
