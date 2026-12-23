//! Replay the original rental and cash book. Re-feed the actual state
//! after each posting. Refusal 8 at collection records a missed payment.
use super::*;
const LOAN_OP: u32 = 1000;
const RENT_OP: u32 = 1001;
const WAGE_OP: u32 = 1002;
const PAY_OP: u32 = 1003;
const RETRY_OP: u32 = 1004;
const AID_OP: u32 = 1010;
impl Month {
    pub(super) fn title(self) -> Check {
        let mut c = self.0.command(Rule::Housing);
        c.emit([
            8, 2, 0, 1, 5, 0, 5, 15, 0, 5, 240, 0, 2, 0, 1, 2, 17, 2, 12, 255,
        ])?;
        c.put(8)?;
        for resident in 0..8 {
            c.emit([resident, resident / 4])?;
        }
        c.emit([3, 0, 0, 1, 4, 3, 4, 6, 0, 2, 1, 2, 3, 0, 4, 6, 5, 6, 7, 4])?;
        c.emit([1, 0, self.due(), 2])?;
        c.emit([900, 2, 0, 0, 0, 4, NONE, NONE, 0])?;
        c.emit([901, 0, 1, 0, 4, 0, 1, LAST + 1, 22, DUE])?;
        self.0.issue(c)
    }
    pub(super) fn rented(self, t: Tape) -> Check {
        let mut w = self.0.out();
        w.packet(t.rest())?;
        self.set(OUT, w.at);
        self.copy(LOAN, 9)
            .emit([0, 1, 0, 0, 0, self.wage() + self.due(), 0, 0, 0])?;
        self.order(0, [LOAN_OP, 5, 1, 0, 0, self.due(), 0, 1000, 1, 1, 15])
    }
    fn order(self, at: u32, order: [u32; 11]) -> Check {
        let mut c = self.0.command(Rule::Ledger);
        c.emit([
            at, 0, 12, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31, 2, 1, 0,
        ])?;
        let n = self.reg(ISSUED);
        c.copy(Span::new(LOAN, if n == 0 { 9 } else { 20 }))?;
        c.put(n)?;
        for i in 0..n {
            c.copy(Span::new(TRADE + 8 * i + 1, 7))?;
        }
        c.put(1)?;
        c.emit(order)?;
        self.0.issue(c)
    }
    pub(super) fn transfer(self, op: u32, amount: u32, at: u32) -> Check {
        let from = u32::from(op != RENT_OP);
        self.order(at, [op, 2, from, 1 - from, 0, amount, 0, 0, 0, 0, 0])
    }
    fn charge(self, op: u32) -> Check {
        self.order(
            self.reg(INSTANT),
            [op, 6, 0, 0, 0, self.get(LOAN + 14), 0, 0, 0, 0, 0],
        )
    }
    pub(super) fn settle(self) -> Check {
        let time = self.reg(INSTANT);
        if time == DUE {
            let need = self.get(LOAN + 14).saturating_sub(self.get(LOAN + 3));
            if self.reg(GIFT) == 1 && need > 0 && self.get(LOAN + 5) >= need {
                self.set(HELP, need);
                return self.transfer(AID_OP, need, DUE);
            }
            return self.assess();
        }
        if time == DUE + 1 && self.get(LOAN + 14) > 0 {
            require(self.reg(MISSED) == 1, Fault::Conflict)?;
            return self.charge(RETRY_OP);
        }
        self.done()
    }
    fn assess(self) -> Check {
        require(self.mode() != 2, Fault::Rejected)?;
        self.charge(PAY_OP)
    }
    fn read_book(self, t: &mut Tape) -> Check {
        let book = t.take(20)?;
        self.copy(LOAN, 20).copy(book)?;
        require(
            self.get(LOAN + 7) == 0 && self.get(LOAN + 8) == 1,
            Fault::Conflict,
        )?;
        require(self.get(LOAN + 18) == 14 * DAY, Fault::Time)?;
        let n = self.reg(ISSUED);
        require(n < 8, Fault::Capacity)?;
        require(t.word()? == 1 && t.word()? == 0, Fault::Conflict)?;
        let mut saved = self.copy(TRADE + 8 * n, 8);
        saved.put(self.get(LOAN))?;
        saved.copy(t.take(7)?)?;
        self.set(ISSUED, n + 1);
        let amount = self.wage() + self.due();
        require(t.word()? == amount, Fault::Conflict)?;
        require(
            t.word()? == 0 && t.word()? == 0 && t.word()? == 0,
            Fault::Conflict,
        )?;
        require(
            t.word()? == self.get(LOAN + 14) && t.word()? == 0,
            Fault::Conflict,
        )
    }
    pub(super) fn posted(self, mut t: Tape) -> Check {
        self.read_book(&mut t)?;
        t.close()?;
        let addr = TRADE + 8 * (self.reg(ISSUED) - 1);
        let op = self.get(addr + 1);
        let code = self.get(addr + 4);
        if code != 0 {
            require(
                code == 8 && matches!(op, PAY_OP | RETRY_OP),
                Fault::Conflict,
            )?;
            self.set(MISSED, self.reg(MISSED) + 1)
        }
        match op {
            LOAN_OP => self.transfer(RENT_OP, self.due(), 1),
            RENT_OP => self.opened(),
            WAGE_OP => self.settle(),
            AID_OP => self.assess(),
            PAY_OP | RETRY_OP => self.done(),
            _ => Err(Fault::Unknown),
        }
    }
    fn opened(self) -> Check {
        let mut w = self.0.out();
        w.put(self.reg(ISSUED))?;
        w.copy(Span::new(TRADE, self.reg(ISSUED) * 8))?;
        self.set(OUT, w.at);
        self.advance()
    }
}
