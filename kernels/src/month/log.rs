//! Append a batch only after all receipts, then expose both immutable
//! checkpoints in order. Reopening requires exact replay of the prefix.
use super::*;
impl Month {
    pub(super) fn batch(self) -> Check {
        let mut w = self.0.out();
        let at = w.room(1)?;
        w.put(self.reg(INSTANT))?;
        w.emit(self.book())?;
        self.instant(&mut w)?;
        w.copy(Span::new(ROLLS, 1 + 4 * self.get(ROLLS)))?;
        w.put(self.reg(CALLS))?;
        w.copy(Span::new(PLANS, self.reg(STOP) - PLANS))?;
        let offset = self.reg(BEFORE);
        let issued = self.reg(ISSUED) - offset;
        w.put(issued)?;
        // The ledger applies a gift before collection, but exposes the
        // receipts of the same instant in operation-ID order.
        self.receipts(&mut w, offset, issued)?;
        w.seal(at);
        self.set(OUT, w.at);
        self.set(ENTRIES, self.reg(ENTRIES) + 1);
        Ok(())
    }
    fn receipts(self, w: &mut Tape, offset: u32, issued: u32) -> Check {
        require(issued <= 3, Fault::Capacity)?;
        let start = TRADE + 8 * offset;
        let mut last = 0;
        for _ in 0..issued {
            let next = (0..issued)
                .map(|i| start + 8 * i)
                .filter(|&p| self.get(p + 1) > last)
                .min_by_key(|&p| self.get(p + 1))
                .ok_or(Fault::Duplicate)?;
            w.copy(Span::new(next, 8))?;
            last = self.get(next + 1);
        }
        Ok(())
    }
    fn header(self, version: u32) -> Check {
        let start = self.reg(FRAME);
        let mut w = self.copy(start, HSIZE);
        w.emit([version, self.reg(INSTANT)])?;
        w.emit(self.book())?;
        w.emit([
            self.reg(HELP),
            self.reg(ASKED),
            self.reg(GIFT),
            self.reg(YES),
            self.reg(MET),
        ])?;
        w.emit([
            self.reg(DAYS),
            self.reg(ENTRIES),
            self.reg(ISSUED),
            self.reg(OUT) - start,
        ])?;
        w.emit([
            self.0.0.arg(4),
            self.0.0.arg(5),
            self.due(),
            self.wage(),
            u32::from(self.flag(1)),
            u32::from(self.flag(16)),
        ])?;
        w.close()
    }
    fn replay(self) -> Check {
        let len = self.reg(OUT) - OUTPUT;
        let r = self.0.0;
        require(r.arg(9) == len, Fault::Conflict)?;
        for i in 0..len {
            require(r.arg(10 + i) == r.get(OUTPUT + i), Fault::Conflict)?;
        }
        Ok(())
    }
    pub(super) fn done(self) -> Check {
        self.batch()?;
        if self.reg(INSTANT) == DUE {
            self.header(1)?;
            if self.mode() == 0 {
                return self.publish();
            }
            if self.mode() == 3 {
                self.replay()?;
            }
            self.set(FRAME, self.reg(OUT));
            self.set(OUT, self.reg(OUT) + HSIZE);
        }
        self.advance()
    }
    pub(super) fn end(self) -> Check {
        self.draw(4, 0)?;
        let mut w = self.0.out();
        w.copy(Span::new(ROLLS + 1, 4))?;
        w.packet(Span::new(GROUP, 10 * self.reg(MET)))?;
        self.exchange(&mut w)?;
        self.set(OUT, w.at);
        self.header(2)?;
        self.publish()
    }
    fn publish(self) -> Check {
        self.put(STATUS, 0);
        self.put(STATUS + 1, self.reg(OUT) - OUTPUT);
        self.put(HEADER, 0);
        Ok(())
    }
}
