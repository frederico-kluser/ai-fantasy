//! Close whole days before a new exercise. A lasting change requires
//! consecutive aligned samples, separate days and a full elapsed day.
use super::*;
#[derive(Default, Clone, Copy)]
struct Window {
    first: u32,
    last: u32,
    count: u32,
    days: u32,
    from: u32,
    through: u32,
}
impl Window {
    fn emit(self, c: &mut Call) -> Check {
        c.emit([
            self.first,
            self.last,
            self.count,
            self.days,
            self.from,
            self.through,
        ])
    }
    fn add(&mut self, index: u32, t: u32) {
        if self.count == 0 {
            self.from = t;
            self.first = index;
            self.days = 1
        } else if self.through / DAY != t / DAY {
            self.days += 1
        }
        self.through = t;
        self.last = index;
        self.count += 1
    }
}
#[derive(Default)]
struct Track {
    fixed: i32,
    trend: i32,
    day: u32,
    window: Window,
    changes: [([u32; 4], Window); 2],
    n: usize,
}
impl Track {
    fn close(&mut self) {
        let w = self.window;
        if w.count < 30 || w.days < 2 || w.through - w.from < DAY {
            return;
        }
        let before = self.fixed;
        self.fixed = (before + self.trend.signum() * 500).clamp(-10000, 10000);
        if before != self.fixed {
            let at = (self.day + 1) * DAY;
            self.changes[self.n] = ([at, before as u32, self.fixed as u32, self.trend as u32], w);
            self.n += 1
        }
        self.window = Window::default()
    }
    fn advance(&mut self, t: u32) {
        let day = t / DAY;
        while self.day < day && self.trend != 0 {
            self.close();
            self.trend -= self.trend.signum() * (self.trend.abs() / 10).max(1);
            if self.trend.abs() < 6000 {
                self.window = Window::default()
            }
            self.day += 1
        }
        self.day = day
    }
    fn train(&mut self, t: u32, signal: i32, rate: i32, index: u32) {
        self.advance(t);
        self.trend += (signal - self.trend) * rate / 10000;
        if self.trend.abs() >= 6000 && self.trend.signum() == signal.signum() {
            self.window.add(index, t)
        } else {
            self.window = Window::default()
        }
    }
    fn write(self, c: &mut Call) -> Check {
        let value = (self.fixed + self.trend * 3000 / 10000).clamp(-10000, 10000);
        c.emit([
            self.fixed as u32,
            self.trend as u32,
            value as u32,
            u32::from(self.window.count != 0),
        ])?;
        if self.window.count != 0 {
            self.window.emit(c)?
        }
        c.put(self.n as u32)?;
        for &(result, w) in &self.changes[..self.n] {
            c.emit(result)?;
            w.emit(c)?
        }
        Ok(())
    }
}
struct Student {
    id: u32,
    n: u32,
    since: u32,
    end: u32,
    novelty: i32,
    rhythm: i32,
}
impl Student {
    fn practice(&self, l: List, i: u32) -> Check<(i32, i32)> {
        let (v, b) = (l.at(i, 2), l.at(i, 3));
        let (importance, fidelity) = ((v & 16383) as i32, ((v >> 14) & 16383) as i32);
        let channel = (v >> 28) & 3;
        let signal = [-10000, -5000, 5000, 10000][(v >> 30) as usize];
        let (age, carer, view) = (b & 255, b & 256 != 0, (b >> 9) & 3);
        let speaker = ((b >> 11) & 63).wrapping_sub(1);
        let named = speaker != NONE;
        require(
            !named || (speaker < self.n && speaker != self.id),
            Fault::Denied,
        )?;
        let permitted = match channel {
            0 => view == 3 && named,
            2 => view == 1,
            _ => view == 0,
        };
        require(permitted && (!carer || named) && age < 255, Fault::Denied)?;
        require(
            importance <= 10000 && (3000..=10000).contains(&fidelity),
            Fault::Denied,
        )?;
        let sensitivity = if channel == 1 {
            self.rhythm
        } else {
            self.novelty
        };
        let base = 1000 + (sensitivity - 5000) / 10;
        let adjusted = if age >= 18 {
            base / 2
        } else {
            base + 250 * i32::from(carer)
        };
        let rate = adjusted * importance / 10000 * fidelity / 10000;
        require(rate != 0, Fault::Denied)?;
        Ok((signal, rate))
    }
    fn replay(&self, c: &mut Call, l: List) -> Check {
        let mut track = Track::default();
        let mut samples = [[0; 2]; 61];
        require(l.n <= 61, Fault::Capacity)?;
        let mut mask = (1u64 << l.n) - 1;
        let key = |i| (l.at(i, 0), l.at(i, 3) >> 17);
        for j in 0..l.n {
            let i = (0..l.n)
                .filter(|i| mask & (1 << i) != 0)
                .min_by_key(|&i| key(i))
                .ok_or(Fault::Missing)?;
            mask &= !(1 << i);
            let (t, alias) = key(i);
            require(
                t >= self.since && t <= self.end && alias > 0 && l.at(i, 1) > 0,
                Fault::Denied,
            )?;
            let (signal, rate) = self.practice(l, i)?;
            require(
                !(0..i).any(|k| l.at(k, 1) == l.at(i, 1) || key(i) == key(k)),
                Fault::Duplicate,
            )?;
            track.train(t, signal, rate, j);
            samples[j as usize] = [rate as u32, track.trend as u32]
        }
        track.advance(self.end);
        track.write(c)?;
        c.put(l.n)?;
        for &row in &samples[..l.n as usize] {
            c.emit(row)?
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let p = Student {
        id: c.next()?,
        n: c.range(1, 32)?,
        since: c.next()?,
        end: c.next()?,
        novelty: c.range(0, 10000)? as i32,
        rhythm: c.range(0, 10000)? as i32,
    };
    require(p.id < p.n && p.since <= p.end, Fault::Invalid)?;
    let l = c.table(4)?;
    p.replay(c, l)
}
