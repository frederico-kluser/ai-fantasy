//! Chronological closure precedes openings and changes. A completed
//! reservation may satisfy a goal precisely at the deadline.
use super::*;
impl Diary {
    fn record(&mut self, row: [u32; 5]) -> Check {
        require(self.log < HISTORY, Fault::Capacity)?;
        self.events[self.log] = row;
        self.log += 1;
        Ok(())
    }
    fn index(&self, id: u32) -> Check<u32> {
        (0..self.opened)
            .find(|&i| self.plans.at(i, 0) == id)
            .ok_or(Fault::Invalid)
    }
    fn notice(&self, partner: u32, now: u32) -> Option<(u32, u32)> {
        let l = self.news;
        (0..l.n)
            .filter(|&j| l.at(j, 0) == partner && l.at(j, 1) <= now && partner != NONE)
            .map(|j| (l.at(j, 1), l.at(j, 2)))
            .min_by_key(|row| row.0)
    }
    fn close(&mut self, i: u32, entry: [u32; 5]) -> Check {
        let [id, at, cause, reason, _] = entry;
        self.state[i as usize] = Status {
            blocker: 0,
            reason,
            end: at,
        };
        self.record(entry)?;
        for j in 0..self.opened {
            let other = &mut self.state[j as usize];
            if other.blocker == id {
                other.blocker = 0;
                self.record([self.plans.at(j, 0), at, cause, 2, id])?
            }
        }
        Ok(())
    }
    fn deadline(&self, i: u32, now: u32) -> Option<[u32; 5]> {
        if self.state[i as usize].reason != 0 {
            return None;
        }
        let l = self.plans;
        let (id, due) = (l.at(i, 0), l.at(i, 5));
        if let Some((at, cause)) = self.notice(l.at(i, 8), now)
            && at < due
        {
            return Some([id, at, cause, 6, NONE]);
        }
        let changes = self.changes;
        let done = |j| changes.at(j, 0) == id && changes.at(j, 1) == now && changes.at(j, 3) == 4;
        if now < due || now == due && (self.changed..changes.n).any(done) {
            return None;
        }
        Some([id, due, l.at(i, 2), 7, NONE])
    }
    fn expire(&mut self, now: u32) -> Check {
        for _ in 0..self.opened {
            let next = (0..self.opened)
                .filter_map(|i| self.deadline(i, now).map(|row| (i, row)))
                .min_by_key(|(_, a)| (a[1], a[0]));
            let Some((i, row)) = next else { break };
            self.close(i, row)?
        }
        Ok(())
    }
    fn create(&mut self, at: u32) -> Check {
        let l = self.plans;
        while self.opened < l.n && l.at(self.opened, 1) == at {
            let i = self.opened;
            let (motive, partner) = (l.at(i, 3), l.at(i, 8));
            require(
                l.at(i, 0) != NONE && motive <= 3 && l.at(i, 5) > at,
                Fault::Invalid,
            )?;
            require(
                l.at(i, 4) <= 10000 && l.at(i, 6) <= 10000 && l.at(i, 7) < 1 << 24,
                Fault::Invalid,
            )?;
            require((motive == 3) == (partner != NONE), Fault::Invalid)?;
            if partner != NONE {
                require(
                    partner < self.residents && partner != self.owner,
                    Fault::Invalid,
                )?;
                require(self.notice(partner, at).is_none(), Fault::Invalid)?
            }
            self.record([l.at(i, 0), at, l.at(i, 2), 0, NONE])?;
            self.opened += 1
        }
        Ok(())
    }
    fn pause(&mut self, i: u32, blocker: u32) -> Check {
        require(
            self.state[i as usize].blocker == 0 && blocker != 0,
            Fault::Invalid,
        )?;
        let mut next = blocker;
        for _ in 0..self.opened {
            if next == 0 || next == NONE {
                break;
            }
            let j = self.index(next)?;
            let other = self.state[j as usize];
            require(j != i && other.reason == 0, Fault::Invalid)?;
            next = other.blocker
        }
        require(next == 0 || next == NONE, Fault::Invalid)?;
        self.state[i as usize].blocker = blocker;
        Ok(())
    }
    fn change(&mut self, j: u32) -> Check {
        let l = self.changes;
        let [id, at, cause, kind, other] = core::array::from_fn(|k| l.at(j, k as u32));
        let i = self.index(id)?;
        let s = self.state[i as usize];
        require(s.reason == 0, Fault::Invalid)?;
        require(matches!(kind, 1 | 5) || other == NONE, Fault::Invalid)?;
        match kind {
            1 => self.pause(i, other)?,
            2 => {
                require(s.blocker != 0, Fault::Invalid)?;
                self.state[i as usize].blocker = 0
            }
            3 => {}
            4 => require(
                self.books[..self.n]
                    .iter()
                    .any(|b| b[3] <= at && b[5] & (1 << i) != 0),
                Fault::Invalid,
            )?,
            5 => {
                let target = self.index(other)?;
                require(
                    self.plans.at(i, 1) != at && self.plans.at(target, 1) == at,
                    Fault::Invalid,
                )?
            }
            _ => return Err(Fault::Invalid),
        }
        let row = [id, at, cause, kind, other];
        if kind >= 3 {
            self.close(i, row)
        } else {
            self.record(row)
        }
    }
    pub(super) fn revise(&mut self, now: u32) -> Check {
        self.expire(now)?;
        self.create(now)?;
        let l = self.changes;
        while self.changed < l.n && l.at(self.changed, 1) == now {
            self.change(self.changed)?;
            self.changed += 1
        }
        Ok(())
    }
}
