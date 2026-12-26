//! Title and custody are independent. A loan survives inheritance,
//! while a repair needs exclusive time and a piece available at start.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Tool {
    condition: u32,
    shares: [u32; PEOPLE],
    busy: u32,
    user: u32,
    from: u32,
    until: u32,
}
impl Tool {
    pub const fn empty() -> Self {
        Self {
            condition: 0,
            shares: [0; PEOPLE],
            busy: 0,
            user: NONE,
            from: NONE,
            until: NONE,
        }
    }
    fn available(&self, p: u32) -> u32 {
        self.shares.get(p as usize).copied().unwrap_or(0)
    }
    fn emit(&self, c: &mut Call, cut: u32) -> Check {
        if self.user != NONE && cut < self.until {
            c.emit([self.user, self.from, self.until])?
        } else {
            c.emit([NONE; 3])?
        }
        c.put(self.shares.iter().filter(|&&a| a > 0).count() as u32)?;
        for (i, &share) in self.shares.iter().enumerate() {
            if share > 0 {
                c.emit([i as u32, share])?
            }
        }
        Ok(())
    }
}
impl Book {
    pub(super) fn open_tools(&mut self) -> Check {
        let t = self.implements;
        require(t.n <= TOOLS as u32, Fault::Capacity)?;
        unique(t, 0)?;
        for i in 0..t.n {
            self.asset(t, i, 3)?;
            require(
                t.at(i, 1) < self.pop && t.at(i, 2) < self.pop,
                Fault::Missing,
            )?;
            self.tools[i as usize].condition = t.at(i, 6);
            self.tools[i as usize].shares[t.at(i, 1) as usize] = 10000
        }
        Ok(())
    }
    pub(super) fn authorize(&self, e: Event) -> Check {
        let i = index(self.implements, e.v(0))?;
        require(e.v(2) < self.pop, Fault::Missing)?;
        require(e.v(1) != e.v(2), Fault::Denied)?;
        require(
            self.tools[i as usize].available(e.v(1)) >= e.v(3),
            Fault::Funds,
        )
    }
    pub(super) fn assign(&mut self, e: Event) -> Check {
        self.authorize(e)?;
        let i = index(self.implements, e.v(0))?;
        let tool = &mut self.tools[i as usize];
        tool.shares[e.v(1) as usize] -= e.v(3);
        tool.shares[e.v(2) as usize] += e.v(3);
        Ok(())
    }
    pub(super) fn lend(&mut self, e: Event) -> Check {
        let i = index(self.implements, e.v(0))?;
        require(e.v(2) < self.pop, Fault::Missing)?;
        require(
            self.implements.at(i, 2) == e.v(1) && e.v(1) != e.v(2),
            Fault::Denied,
        )?;
        let tool = &mut self.tools[i as usize];
        require(tool.busy <= e.at() && e.at() < e.v(3), Fault::Denied)?;
        tool.busy = e.v(3);
        tool.until = e.v(3);
        tool.user = e.v(2);
        tool.from = e.at();
        Ok(())
    }
    fn piece(&self, e: Event, place: u32) -> Check {
        let k = self.find_lot(e.v(4)).map_err(|_| Fault::Denied)?;
        let lot = &self.lots[k];
        let t = self.roots;
        let row = lot.base;
        let unit = self.catalog.at(index(self.catalog, lot.resource)?, 1);
        require(
            unit == 3 && t.at(row, 6) == place && t.at(row, 8) > 0,
            Fault::Denied,
        )?;
        require(t.at(row, 4) == NONE || e.at() < t.at(row, 4), Fault::Denied)?;
        require(lot.available <= e.v(2), Fault::Denied)?;
        let a = index(self.owners, lot.account)?;
        require(self.owners.at(a, 3) & (1 << e.v(1)) != 0, Fault::Denied)
    }
    pub(super) fn repair(&mut self, e: Event) -> Check {
        let i = index(self.implements, e.v(0))?;
        let tool = &self.tools[i as usize];
        require(
            self.implements.at(i, 2) == e.v(1) && tool.condition < e.v(3),
            Fault::Denied,
        )?;
        let place = self.implements.at(i, 4);
        let j = index(self.places, place)?;
        require(self.places.at(j, 2) & (1 << e.v(1)) != 0, Fault::Denied)?;
        require(
            e.v(2) < e.at() && tool.busy <= e.v(2) && self.repairs[e.v(1) as usize] <= e.v(2),
            Fault::Denied,
        )?;
        self.piece(e, place)?;
        self.debit(e)?;
        self.repairs[e.v(1) as usize] = e.at();
        let tool = &mut self.tools[i as usize];
        tool.condition = e.v(3);
        tool.busy = e.at();
        Ok(())
    }
    pub(super) fn emit_tools(&self, c: &mut Call) -> Check {
        let t = self.implements;
        c.put(t.n)?;
        for i in ordered(t, 0) {
            let tool = &self.tools[i as usize];
            c.emit([
                t.at(i, 0),
                t.at(i, 2),
                t.at(i, 3),
                t.at(i, 4),
                t.at(i, 5),
                tool.condition,
            ])?;
            tool.emit(c, self.cut)?
        }
        Ok(())
    }
}
