//! The compatibility streams are sequential. Potential emitters,
//! spatial awareness and physiology are prepared by the whole block.
use super::{Frame, perceive};
use crate::{
    people::*,
    rules::{Call, Check, NONE},
    streams::{Chance, Key, Options, Streams},
    weather::{Aware, Now},
};
const CAUSES: [&[u32]; 18] = [
    &[0, 11],
    &[0, 1],
    &[4, 5, 0, 10],
    &[0, 3],
    &[2],
    &[2, 7],
    &[4, 9, 2],
    &[2, 6, 9],
    &[4, 1],
    &[4, 0],
    &[7, 9],
    &[7],
    &[1, 12],
    &[1, 7],
    &[3, 13],
    &[12, 8],
    &[12, 1],
    &[14, 12],
];
const VOCAL: u32 = (1 << 1) | (1 << 5) | (1 << 9) | (1 << 11) | (1 << 12) | (1 << 17);
// Each workspace offset is private to one row. At most 64 pairs,
// 8x16 cause words, 144 emissions and 1008 observed signals per tick.
const SEEN: u32 = 16;
const CAUSE: u32 = SEEN + 64;
const EMIT: u32 = CAUSE + 128;
const READ: u32 = EMIT + 144;
const INFO: u32 = READ + 1008;
const READER: u32 = INFO + 16;
impl Frame {
    pub(super) fn scratch(self, offset: u32) -> u32 {
        self.all.r.signal_page() + offset
    }
    fn get(self, offset: u32) -> u32 {
        self.all.r.get(self.scratch(offset))
    }
    fn put(self, offset: u32, value: u32) {
        self.all.r.put(self.scratch(offset), value)
    }
    fn aware(self, a: u32, b: u32) -> Aware {
        let word = self.get(SEEN + a * 8 + b);
        Aware {
            distance: word & 63,
            sees: word & 64 != 0,
            hears: word & 128 != 0,
        }
    }
    pub(super) fn prepare(self, now: Now) {
        let r = self.all.r;
        let (a, b) = (r.lane / 8, r.lane % 8);
        if self.here(a) && self.here(b) {
            let seen = now.aware(self.all.actor(a).cell(), self.all.actor(b).cell());
            self.put(
                SEEN + r.lane,
                seen.distance | (seen.sees as u32) << 6 | (seen.hears as u32) << 7,
            )
        }
        r.sync();
        if self.here(a) && self.here(b) {
            self.reader(self.all.actor(a), self.all.actor(b), now)
        }
        if self.here(r.lane) {
            self.intensities(self.all.actor(r.lane))
        }
        r.sync()
    }
    #[inline(never)]
    fn reader(self, a: Actor, b: Actor, now: Now) {
        let slot = READER + (a.id * 8 + b.id) * 4;
        let wary = a.axis(b.id, 6).max(a.axis(b.id, 5)) >= 5000;
        let cold = now.stage.thermal(b.cell()) <= -2000;
        let impaired = a.get(BODY) >= 7500 || a.get(BODY + 6) >= 5000;
        let penalty = 1000 * self.aware(a.id, b.id).bands() + 2000 * impaired as i32;
        self.put(slot, scale(7000 + a.get(APT) / 5 - penalty) as u32);
        self.put(slot + 1, wary as u32 | ((cold as u32) << 1));
        self.put(slot + 2, (10000 - a.effective(1) / 2) as u32);
        self.put(slot + 3, a.get(APT) as u32)
    }
    // Each observer updates its private perspective independently.
    pub(super) fn apply_readings(self) {
        let r = self.all.r;
        let i = r.lane;
        if self.here(i) {
            let a = self.all.actor(i);
            let mut read = 0;
            for j in self.get(INFO + i)..self.get(INFO + i + 1) {
                let code = self.get(READ + j);
                let id = (code >> 3) & 7;
                read |= 1 << id;
                perceive::interpret(a, id, code >> 15)
            }
            for j in 0..8 {
                if read & (1 << j) == 0 {
                    perceive::relax(a, j)
                }
            }
        }
        let emitted = self.get(INFO + 9);
        let events = self.get(INFO + self.all.n);
        for (at, n, dest) in [
            (EMIT, emitted, self.get(INFO + 10)),
            (READ, events, self.get(INFO + 11)),
        ] {
            let mut j = i;
            while j < n {
                r.put(dest + j, self.get(at + j));
                j += r.width;
            }
        }
        r.sync()
    }
    #[inline(never)]
    fn intensities(self, a: Actor) {
        let mut attraction = 0;
        for j in 0..self.all.n {
            if j != a.id && self.here(j) && self.aware(a.id, j).sees {
                attraction = attraction.max(a.axis(j, 4))
            }
        }
        let lying = self.lying & (1 << a.id) != 0;
        let load = ((a.greatest() - 7500) / 4).max(0);
        let control = a.effective(4);
        let hide = if control <= 0 {
            control
        } else {
            (control - load).max(0)
        };
        let mood = |i| a.get(MOOD + i);
        let data = [
            mood(2),
            mood(1),
            mood(3),
            mood(4),
            mood(6),
            mood(7),
            mood(8),
            mood(0),
            mood(9),
            attraction,
            7000 * lying as i32,
            (-a.get(BODY + 5)).max(0),
            a.get(BODY),
            a.get(BODY + 4),
            a.get(BODY + 6),
            hide,
        ];
        for (i, v) in data.into_iter().enumerate() {
            self.put(CAUSE + a.id * 16 + i as u32, v as u32)
        }
    }
}
pub(super) struct Signals<'a> {
    pub time: u32,
    pub frame: Frame,
    pub now: Now,
    pub options: &'a Options,
    pub rng: &'a mut Streams,
}
impl Signals<'_> {
    #[inline(never)]
    fn draw(&mut self, c: &mut Call, id: u32, purpose: u32, d: Chance<'_>) -> Check<u32> {
        let key = Key {
            stream: if purpose == 0 { 4 } else { 5 },
            purpose,
            target: id,
        };
        let mode = match d {
            Chance::Test(x) => (1, x, self.options.likely),
            _ => (2, NONE, self.options.likely),
        };
        let draw = self.rng.roll(key, d, self.options)?;
        draw.emit(c, self.time, key, mode)?;
        Ok(draw.result)
    }
    #[inline(never)]
    fn strongest(&mut self, c: &mut Call, id: u32, signal: usize) -> Check<u32> {
        let p = CAUSE + id * 16;
        let control = self.frame.get(p + 15) as i32;
        let (mut high, mut selected) = (0, NONE);
        for &cause in CAUSES[signal] {
            let value = self.frame.get(p + cause) as i32;
            if value < 5000 {
                continue;
            }
            let probability = scale(bp((value - 5000) * 2, 10000 - control / 2));
            if self.draw(c, id, 0, Chance::Test(probability as u32))? != 0 && value > high {
                high = value;
                selected = cause;
            }
        }
        Ok(selected)
    }
    fn send(&mut self, c: &mut Call) -> Check<u32> {
        let mut count = 0;
        for id in 0..self.frame.all.n {
            if !self.frame.here(id) {
                continue;
            }
            for k in 0..CAUSES.len() {
                let cause = self.strongest(c, id, k)?;
                if cause != NONE {
                    self.frame
                        .put(EMIT + count, id | ((k as u32) << 3) | (cause << 8));
                    count += 1
                }
            }
        }
        Ok(count)
    }
    fn weights(&self, a: Actor, code: u32, signal: usize) -> [u32; 4] {
        let emitter = code & 7;
        let truth = code >> 8;
        let p = READER + (a.id * 8 + emitter) * 4;
        let flags = self.frame.get(p + 1);
        let wary = flags & 1 != 0;
        let cold = flags & 2 != 0;
        let trust = self.frame.get(p + 2) as i32;
        let apt = self.frame.get(p + 3) as i32;
        let tired = matches!(self.now.phase, 0 | 4);
        let mut weights = [0; 4];
        for (i, &cause) in CAUSES[signal].iter().enumerate() {
            let mut x = 10000 + (cause == truth) as i32 * apt;
            if cause == 11 && cold || cause == 12 && tired {
                x *= 2
            }
            if matches!(cause, 2 | 3 | 6 | 10) {
                x = bp(x, trust);
                if wary {
                    x = bp(x, 15000)
                }
            }
            weights[i] = x as u32
        }
        weights
    }
    #[inline(never)]
    fn notice(&mut self, c: &mut Call, a: Actor, code: u32) -> Check<u32> {
        let emitter = code & 7;
        let signal = ((code >> 3) & 31) as usize;
        let seen = self.frame.aware(a.id, emitter);
        let eligible = if VOCAL & (1 << signal) == 0 {
            seen.sees
        } else {
            seen.hears
        };
        if a.id == emitter || !eligible {
            return Ok(NONE);
        }
        let p = self.frame.get(READER + (a.id * 8 + emitter) * 4);
        if self.draw(c, a.id, 1, Chance::Test(p))? == 0 {
            return Ok(NONE);
        }
        let w = self.weights(a, code, signal);
        let i = self.draw(c, a.id, 2, Chance::Weights(&w[..CAUSES[signal].len()]))?;
        Ok(CAUSES[signal][i as usize])
    }
    fn receive(&mut self, c: &mut Call, emitted: u32) -> Check<u32> {
        let mut count = 0;
        for i in 0..self.frame.all.n {
            let a = self.frame.all.actor(i);
            self.frame.put(INFO + i, count);
            if !self.frame.here(i) {
                continue;
            }
            for k in 0..emitted {
                let code = self.frame.get(EMIT + k);
                let cause = self.notice(c, a, code)?;
                if cause == NONE {
                    continue;
                }
                self.frame
                    .put(READ + count, i | (code << 3) | (cause << 15));
                count += 1
            }
        }
        self.frame.put(INFO + self.frame.all.n, count);
        Ok(count)
    }
    pub(super) fn run(&mut self, c: &mut Call) -> Check {
        self.now.emit(c)?;
        if self.frame.mode & 2 == 0 {
            return c.emit([0, 0, 0]);
        }
        let seq = self.rng.seq;
        let pos = c.reserve(1)?;
        let emitted = self.send(c)?;
        let events = self.receive(c, emitted)?;
        c.fill(pos, self.rng.seq - seq);
        self.frame.put(INFO + 9, emitted);
        for (slot, n) in [(10, emitted), (11, events)] {
            c.put(n)?;
            let dest = c.reserve(n)?;
            self.frame
                .put(INFO + slot, c.team().mode.status() as u32 + 2 + dest)
        }
        Ok(())
    }
}
