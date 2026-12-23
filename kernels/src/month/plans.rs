//! The other household allocates first. On the meeting day the friend
//! also needs a confirmed stay before the invitation can succeed.
use super::*;

impl Month {
    pub(super) fn prepare(self, day: u32) -> Check {
        require(day == self.reg(DAYS) && day < 30, Fault::Time)?;
        self.set(TODAY, day);
        self.set(DAYS, day + 1);
        if day == 15 {
            let allowed = !self.flag(16) || self.draw(3, 1)? < 75;
            self.set(YES, u32::from(allowed));
        }
        self.plan(5)
    }
    fn plan(self, id: u32) -> Check {
        self.set(ACTIVE, id);
        let day = self.reg(TODAY);
        let other = u32::from(id == 5);
        let mut c = self.0.command(Rule::Routine);
        c.emit([day, id, other, other, 2, 0, DAY, self.get(LOAN)])?;
        c.emit([2, 1, 0, self.get(LOAN + 3), 0, 1, 1, self.get(LOAN + 5), 0])?;
        let access = u32::from(id != 1);
        c.emit([
            5,
            5,
            15,
            2 * (1 - other),
            5,
            240,
            2 * other,
            2,
            0,
            0,
            2,
            17,
            access,
            12,
            255,
            8,
        ])?;
        self.evidence(id, &mut c)?;
        self.offers(id, &mut c)?;
        self.0.issue(c)
    }
    fn evidence(self, id: u32, c: &mut Tape) -> Check {
        let n = self.reg(ISSUED);
        let first = self.reg(TODAY) == 0;
        let late = id == 0 && self.get(PENDING) != 0;
        let friend = id == 0 && self.reg(COLLECTED) != 0;
        c.put(u32::from(first) + u32::from(late) + u32::from(friend))?;
        if first {
            c.emit([NONE, id, id / 4, 0, 21600, 4])?;
        }
        if late {
            c.copy(Span::new(PENDING + 6, 6))?;
        }
        if friend {
            c.emit([2024, 1, 4, MEET, MEET + 3600, 3])?;
        }
        c.put(n)?;
        for i in 0..n {
            c.put(self.get(TRADE + 8 * i + 1))?;
        }
        let proof = Span::new(PENDING, 6);
        if late {
            c.copy(proof)?;
            c.copy(proof)
        } else {
            c.emit([0, 0])
        }
    }
    fn offers(self, id: u32, c: &mut Tape) -> Check {
        let day = self.reg(TODAY);
        let start = day * DAY + 37800;
        let base = 4000 + 20 * day + 3 * id;
        let rest = [
            base,
            1,
            id / 4,
            start,
            start + 3600,
            12,
            NONE,
            0,
            0,
            start + 3600,
            NONE,
            0,
            NONE,
        ];
        let option = if day == 14 {
            self.shift_offer(id, base, start)
        } else if day == 15 && id != 5 {
            self.meeting_offer(id, start)
        } else {
            c.put(1)?;
            return c.emit(rest);
        };
        c.put(2)?;
        if self.flag(4) {
            c.emit(option)?;
            c.emit(rest)
        } else {
            c.emit(rest)?;
            c.emit(option)
        }
    }

    fn shift_offer(self, id: u32, base: u32, start: u32) -> [u32; 13] {
        let op = if id == 0 { 1002 } else { 1005 };
        let at = DUE + u32::from(id == 0 && self.flag(1));
        [
            base + 1,
            0,
            3,
            start,
            start + 14400,
            8,
            op,
            u32::from(id == 0),
            self.wage(),
            at,
            NONE,
            0,
            NONE,
        ]
    }

    fn meeting_offer(self, id: u32, start: u32) -> [u32; 13] {
        let invited = if id == 0 {
            [1, self.reg(YES), 2025]
        } else {
            [NONE, 0, NONE]
        };
        [
            2023 + id,
            3,
            4,
            start,
            start + 3600,
            18,
            NONE,
            0,
            0,
            start + 3600,
            invited[0],
            invited[1],
            invited[2],
        ]
    }
    pub(super) fn planned(self, mut t: Tape) -> Check {
        let id = self.reg(ACTIVE);
        let at = self.reg(STOP);
        let mut w = self.copy(at, A + 512 - at);
        w.room(1)?;
        w.put(id)?;
        w.copy(t.take(7)?)?;
        let money = t.take(5)?;
        let pending = t.table(5)?;
        require(pending.n == 1 || pending.n == 6, Fault::Conflict)?;
        if id == 0 {
            w.copy(money)?;
            w.copy(pending)?;
        }
        let journal = t.rest();
        require(
            journal.n >= 13 && journal.get(self.0.0, 0) == 1,
            Fault::Conflict,
        )?;
        w.copy(journal)?;
        w.seal(at);
        self.set(STOP, w.at);
        self.set(CALLS, self.reg(CALLS) + 1);
        let chosen = journal.get(self.0.0, 2);
        match id {
            5 => self.plan(if self.reg(TODAY) == 15 { 1 } else { 0 }),
            1 => {
                self.set(COLLECTED, u32::from(chosen == 2024));
                self.plan(0)
            }
            _ => self.tenant(chosen, money, pending, journal),
        }
    }
    fn tenant(self, chosen: u32, money: Span, pending: Span, journal: Span) -> Check {
        let r = self.0.0;
        if chosen == 2023 {
            self.set(MET, 1);
        }
        self.set(COLLECTED, 0);
        let mut proof = self.copy(PENDING, 12);
        proof.copy(pending)?;
        if pending.n > 1 {
            let at = journal.get(r, 1);
            proof.emit([chosen, 0, 3, at, at + journal.get(r, 5), 0])?;
        }
        let paid = money.get(r, 2);
        if paid != 0 {
            require(paid == self.wage(), Fault::Conflict)?;
            return self.transfer(1002, paid, self.reg(INSTANT));
        }
        self.settle()
    }
    pub(super) fn gather(self) -> Check {
        let mut c = self.0.command(Rule::Gather);
        c.emit([8, 5, 5, 15, 5, 240, 2, 0, 2, 17, 12, 255, 0, 2])?;
        for id in 0..2 {
            c.emit([2023 + id, id, 4, MEET, MEET + 3600, 3])?;
        }
        c.emit([0, 1, 2025, 4, MEET, MEET + 3600, 3, 2025, MEET])?;
        self.0.issue(c)
    }
    pub(super) fn gathered(self, mut t: Tape) -> Check {
        self.copy(GROUP, 10).copy(t.take(10)?)?;
        t.close()?;
        self.history()
    }
}
