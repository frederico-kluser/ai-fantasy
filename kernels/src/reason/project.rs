//! Conditional probability mass flows through each successful step.
//! A failure consumes search budget without leaking a partial projection.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Reader {
    pub person: Person,
    pub topics: List,
    pub cues: List,
}
impl Reader {
    fn view(self, topic: u32) -> Attempt<View> {
        let mut matching = (0..self.topics.n).filter(|&i| self.topics.at(i, 0) == topic);
        let i = matching.next().ok_or(INVALID)?;
        if matching.next().is_some() {
            return Err(INVALID);
        }
        let v = View {
            topic,
            accepted: self.topics.at(i, 1),
            cues: self.cues,
        };
        v.validate(self.person.at).map_err(|_| INVALID)?;
        Ok(v)
    }
    fn anticipate(self, b: &mut Budget, s: Step) -> Attempt<Prediction> {
        let v = self.view(s.topic)?;
        let total = v.matching().count() as u32;
        let supports = v.matching().filter(|&i| v.get(i, 0) == s.version).count() as u32;
        let mut estimates = Estimates::default();
        let chance = if s.path == 0 {
            if total == 0 {
                return Err(1);
            }
            supports * 10000 / total
        } else {
            estimates = v.follow(self.person, s.path, b)?;
            if estimates.uncertain() {
                return Err(11);
            }
            let last = estimates.rows[estimates.n - 1];
            if last[3] == s.version { last[4] } else { 0 }
        };
        let row = [
            s.id,
            s.topic,
            s.version,
            u32::from(s.path != 0),
            v.accepted,
            chance,
            supports,
            total,
        ];
        Ok(Prediction { row, estimates })
    }
    pub fn surprises(self, c: &mut Call, l: List, cut: u32) -> Check {
        let mut changed = 0u64;
        for i in 0..l.n {
            if l.at(i, 4) != l.at(i, 5) || l.at(i, 6) == 0 {
                continue;
            }
            require(l.at(i, 3) > 0 && l.at(i, 6) <= 10000, Fault::Invalid)?;
            let v = self.view(l.at(i, 3)).map_err(|_| Fault::Denied)?;
            let fresh = v
                .matching()
                .any(|k| v.get(k, 0) == v.accepted && v.get(k, 4) > cut);
            if fresh && v.accepted != NONE && v.accepted != l.at(i, 4) {
                changed |= 1 << i
            }
        }
        c.put(changed.count_ones())?;
        for i in 0..l.n {
            if changed & (1 << i) == 0 {
                continue;
            }
            let v = self.view(l.at(i, 3)).map_err(|_| Fault::Denied)?;
            c.emit([
                l.at(i, 0),
                l.at(i, 1),
                l.at(i, 2),
                v.topic,
                l.at(i, 4),
                v.accepted,
                self.person.at,
            ])?
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct Step {
    id: u32,
    time: u32,
    gain: i32,
    topic: u32,
    version: u32,
    path: u32,
    loss: i32,
}
impl Step {
    fn read(r: List, i: u32) -> Self {
        Self {
            id: r.at(i, 0),
            time: r.at(i, 1),
            gain: r.at(i, 2) as i32,
            topic: r.at(i, 3),
            version: r.at(i, 4),
            path: r.at(i, 5),
            loss: r.at(i, 6) as i32,
        }
    }
    fn valid(self, p: Person) -> Check {
        require(
            self.id > 0 && self.time > 0 && self.gain.unsigned_abs() <= 10000,
            Fault::Invalid,
        )?;
        require((-10000..=0).contains(&self.loss), Fault::Invalid)?;
        if self.topic == 0 {
            return require(
                self.version == 0 && self.path == 0 && self.loss == 0,
                Fault::Invalid,
            );
        }
        require(self.version > 0 && self.path >> 30 == 0, Fault::Invalid)?;
        let n = path_len(self.path)?;
        require(
            n == 0 || (self.path & 1023).wrapping_sub(1) != p.id,
            Fault::Invalid,
        )
    }
    fn repeats(self, steps: List, index: u32) -> bool {
        (0..index).any(|i| {
            self.id == steps.at(i, 0)
                || (self.topic != 0 && self.topic == steps.at(i, 3) && self.path == steps.at(i, 5))
        })
    }
}
pub(super) fn validate(steps: List, p: Person, time: u32) -> Check {
    require(
        (1..=3).contains(&steps.n) && steps.at(0, 1) == time,
        Fault::Invalid,
    )?;
    for i in 0..steps.n {
        Step::read(steps, i).valid(p)?
    }
    Ok(())
}
#[derive(Clone, Copy, Default)]
struct Prediction {
    row: [u32; 8],
    estimates: Estimates,
}
#[derive(Default)]
pub(super) struct Path {
    predicted: [Prediction; 3],
    count: usize,
    outcomes: [[u32; 4]; 4],
    len: usize,
    mass: u32,
    value: i32,
    last: u32,
}
impl Path {
    fn branch(&mut self, id: u32, p: u32, loss: i32, refused: bool) {
        if p > 0 {
            self.outcomes[self.len] = [id, u32::from(refused), p, (self.value + loss) as u32];
            self.len += 1
        }
    }
    fn imagine(&mut self, b: &mut Budget, r: Reader, s: Step) -> Attempt<()> {
        if s.topic == 0 {
            b.take(2)?;
        } else {
            let forecast = r.anticipate(b, s)?;
            b.take(2)?;
            b.take(2)?;
            let success = self.mass * forecast.row[5] / 10000;
            self.branch(s.id, self.mass - success, s.loss, true);
            self.mass = success;
            self.predicted[self.count] = forecast;
            self.count += 1
        }
        self.last = s.id;
        self.value += s.gain;
        Ok(())
    }
    pub fn write(self, c: &mut Call) -> Check {
        c.put(self.count as u32)?;
        for p in &self.predicted[..self.count] {
            c.emit(p.row)?;
            p.estimates.write(c)?
        }
        c.put(self.len as u32)?;
        for &o in &self.outcomes[..self.len] {
            c.emit(o)?
        }
        Ok(())
    }
    pub fn estimate(&self) -> [u32; 2] {
        let sum = self.outcomes[..self.len]
            .iter()
            .map(|r| i64::from(r[2]) * i64::from(r[3] as i32))
            .sum::<i64>();
        [if self.mass == 0 { 10 } else { 0 }, (sum / 10000) as u32]
    }
    pub fn explore(
        r: Reader,
        b: &mut Budget,
        steps: List,
        depth: u32,
        option: [u32; 2],
    ) -> Attempt<Self> {
        let mut state = Self {
            mass: 10000,
            value: option[0] as i32,
            ..Self::default()
        };
        let mut at = u64::from(r.person.at);
        for i in 0..steps.n {
            if i >= depth {
                return Err(3);
            }
            b.take(1)?;
            let s = Step::read(steps, i);
            at += u64::from(s.time);
            if at > u64::from(option[1]) {
                return Err(9);
            }
            if s.repeats(steps, i) {
                return Err(5);
            }
            state.imagine(b, r, s)?;
            if state.mass == 0 {
                break;
            }
        }
        state.branch(state.last, state.mass, 0, false);
        Ok(state)
    }
}
