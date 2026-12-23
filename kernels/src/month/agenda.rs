//! Two calendars for the same 36 events. The queue takes the least
//! pending key. The grid groups nonempty instants and sorts by phase.
//! Empty seconds cannot change state in this experiment.
use super::*;
const COUNT_ALL: u32 = 36;
const CLOSE: u32 = 0;
const PAY: u32 = 1;
const CHECK: u32 = 2;
const INTENT: u32 = 3;
fn event(i: u32) -> [u32; 3] {
    match i {
        30 => [DUE, CHECK, 2800],
        31 => [DUE + 1, CHECK, 2801],
        32 => [MEET, INTENT, 2802],
        33 => [14 * DAY, INTENT, 2804],
        34 => [MEET + 30, CLOSE, 2805],
        35 => [LAST, CLOSE, 2803],
        _ => [if i == 14 { DUE } else { (i * DAY).max(2) }, PAY, 6000 + i],
    }
}
impl Month {
    fn key(self, i: u32) -> [u32; 3] {
        let p = AGENDA + 3 * i;
        [self.get(p), self.get(p + 1), self.get(p + 2)]
    }
    #[inline(never)]
    pub(super) fn calendar(self) -> Check {
        for i in 0..COUNT_ALL {
            let id = if self.flag(4) { COUNT_ALL - 1 - i } else { i };
            let row = event(id);
            let mut j = i;
            while self.flag(8) && j > 0 && self.key(j - 1) > row {
                self.copy(AGENDA + 3 * j, 3).emit(self.key(j - 1))?;
                j -= 1;
            }
            self.copy(AGENDA + 3 * j, 3).emit(row)?;
        }
        Ok(())
    }
    fn front(self, first: u32) -> [u32; 3] {
        if !self.flag(8) {
            let mut best = first;
            for j in first + 1..COUNT_ALL {
                if self.key(j) < self.key(best) {
                    best = j;
                }
            }
            for k in 0..3 {
                let a = AGENDA + 3 * first + k;
                let b = AGENDA + 3 * best + k;
                let x = self.get(a);
                self.put(a, self.get(b));
                self.put(b, x);
            }
        }
        self.key(first)
    }
    fn pop(self) -> Check<(u32, u32)> {
        let first = self.reg(INDEX);
        require(first < COUNT_ALL, Fault::Time)?;
        let [time, phase, id] = self.front(first);
        require(time > self.reg(INSTANT), Fault::Time)?;
        self.set(CURRENT, first);
        let mut j = first + 1;
        while j < COUNT_ALL && self.front(j)[0] == time {
            j += 1;
        }
        self.set(INDEX, j);
        self.set(INSTANT, time);
        self.set(BEFORE, self.reg(ISSUED));
        self.set(CALLS, 0);
        self.set(STOP, PLANS);
        self.put(ROLLS, 0);
        Ok((phase, id))
    }
    pub(super) fn advance(self) -> Check {
        loop {
            let (phase, id) = self.pop()?;
            match phase {
                PAY => return self.prepare(id - 6000),
                INTENT if id == 2804 => self.arrange()?,
                INTENT if self.reg(MET) != 0 => return self.gather(),
                _ => (),
            }
            self.batch()?;
            if self.reg(INSTANT) == LAST {
                return self.end();
            }
        }
    }
    pub(super) fn instant(self, w: &mut Tape) -> Check {
        let i = self.reg(CURRENT);
        w.put(self.reg(INDEX) - i)?;
        for j in i..self.reg(INDEX) {
            let [_, phase, id] = self.key(j);
            w.emit([id, phase])?;
        }
        Ok(())
    }
    pub(super) fn draw(self, purpose: u32, entity: u32) -> Check<u32> {
        let r = self.0.0;
        let rolls = self.get(ROLLS);
        require(rolls < 3, Fault::Capacity)?;
        let key = Key(r.arg(4), r.arg(5));
        let address = [0x40000001, (1000 << 8) | purpose, entity, self.reg(INSTANT)];
        let result = key.draw(address, 100, 64).ok_or(Fault::Rejected)?;
        self.copy(ROLLS + 1 + 4 * rolls, 4).emit([
            purpose,
            result.value,
            result.word,
            result.attempt,
        ])?;
        self.put(ROLLS, rolls + 1);
        Ok(result.value)
    }
    fn arrange(self) -> Check {
        if self.flag(16) && self.draw(1, 0)? < 60 {
            self.set(ASKED, 1);
            self.set(GIFT, u32::from(self.draw(2, 4)? < 50))
        }
        Ok(())
    }
}
