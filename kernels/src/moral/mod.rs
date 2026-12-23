//! MEN-05. Rebuild a word given to a friend from the actor's original
//! receipts. A proposal alone cannot create guilt or count as an act.
mod receipts;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use receipts::Proposals;
const MAX: usize = 12;
struct Book {
    word: [u32; 5],
    at: u32,
    conviction: u32,
    rows: List,
    events: [[u32; 12]; MAX],
    n: usize,
    threats: [[u32; 3]; 20],
    nw: usize,
}
fn order(l: List) -> Check<[u32; 20]> {
    let key = |i| (l.at(i, 0), l.at(i, 1), l.at(i, 3), l.at(i, 5), l.at(i, 2));
    let mut order = [0; 20];
    require(l.n <= 20, Fault::Capacity)?;
    for i in 0..l.n {
        let mut j = i as usize;
        while j > 0 && key(order[j - 1]) > key(i) {
            order[j] = order[j - 1];
            j -= 1
        }
        order[j] = i
    }
    Ok(order)
}
impl Book {
    fn read(c: &mut Call) -> Check<Self> {
        let word = [c.next()?, c.next()?, c.next()?, c.next()?, c.next()?];
        let [owner, id, since, friend, conviction] = word;
        let at = c.next()?;
        require(
            id > 0 && owner != friend && at >= since && conviction <= 10000,
            Fault::Invalid,
        )?;
        Ok(Self {
            word,
            at,
            conviction,
            rows: c.table(13)?,
            events: [[0; 12]; MAX],
            n: 0,
            threats: [[0; 3]; 20],
            nw: 0,
        })
    }
    fn threat(&self, cut: u32) -> [u32; 2] {
        for &[t, who, loss] in &self.threats[..self.nw] {
            if t == cut {
                return [who, loss];
            }
        }
        [NONE, 0]
    }
    fn warn(&mut self, i: u32) -> Check {
        let l = self.rows;
        if l.at(i, 5) != self.word[3] {
            return Ok(());
        }
        let (at, who, loss) = (l.at(i, 0), l.at(i, 6), l.at(i, 7));
        require(
            who != NONE && who != self.word[0] && (1..=10000).contains(&loss),
            Fault::Denied,
        )?;
        let prior = self.threat(at);
        if prior[0] != NONE {
            return require(prior == [who, loss], Fault::Denied);
        }
        require(self.nw < self.threats.len(), Fault::Capacity)?;
        self.threats[self.nw] = [at, who, loss];
        self.nw += 1;
        Ok(())
    }
    fn breach(&mut self, i: u32, refs: &Proposals) -> Check {
        let l = self.rows;
        let (cause, id, t) = (l.at(i, 5), l.at(i, 6), l.at(i, 1));
        if let Some(prev) = self.events[..self.n].iter().find(|e| e[0] == cause) {
            return require(prev[1] == id && prev[2] == t, Fault::Denied);
        }
        refs.check(self, i)?;
        let (alias, importance, fidelity) = (l.at(i, 9), l.at(i, 10), l.at(i, 11));
        require(
            alias != NONE && alias > 0 && l.at(i, 12) == 5,
            Fault::Denied,
        )?;
        require(importance <= 10000 && fidelity <= 10000, Fault::Denied)?;
        let guilt = importance * fidelity / 10000;
        let before = self.conviction;
        let after = (before + guilt / 1000).min(10000);
        require(self.n < MAX, Fault::Capacity)?;
        self.events[self.n] = [
            cause,
            id,
            t,
            l.at(i, 0),
            guilt,
            before,
            after,
            alias,
            NONE,
            NONE,
            0,
            NONE,
        ];
        self.conviction = after;
        self.n += 1;
        Ok(())
    }
    fn repair(&mut self, i: u32, flag: u32) -> Check {
        let l = self.rows;
        let (code, t, at) = (l.at(i, 6), l.at(i, 1), l.at(i, 0));
        let row = self.events[..self.n]
            .iter_mut()
            .find(|e| e[0] == l.at(i, 5))
            .ok_or(Fault::Denied)?;
        require(code != 0 && code != NONE && t >= row[3], Fault::Denied)?;
        if flag == 7052 {
            if row[8] != NONE {
                return require(row[8] == code, Fault::Denied);
            }
            require(row[4] != 0, Fault::Denied)?;
            row[8] = code;
            row[9] = at;
        } else {
            require(code == row[8] && t >= row[9], Fault::Denied)?;
            let answer = flag - 7052;
            if row[10] != 0 {
                return require(answer == row[10], Fault::Denied);
            }
            row[10] = answer;
            row[11] = at;
        }
        Ok(())
    }
    fn apply(&mut self, i: u32, refs: &Proposals) -> Check {
        let l = self.rows;
        let flag = l.at(i, 3);
        let (time, acted) = (l.at(i, 0), l.at(i, 1));
        if l.at(i, 8) != 1 || l.at(i, 4) != self.word[1] || !(7050..=7054).contains(&flag) {
            return Ok(());
        }
        if time > self.at || acted < self.word[2] {
            return Ok(());
        }
        require(acted <= time, Fault::Denied)?;
        if flag == 7050 {
            return self.warn(i);
        }
        require(l.at(i, 7) == self.word[3], Fault::Denied)?;
        if flag == 7051 {
            return self.breach(i, refs);
        }
        self.repair(i, flag)
    }
    fn write(&self, c: &mut Call) -> Check {
        c.put(self.conviction)?;
        c.emit(self.threat(self.at))?;
        c.put(self.n as u32)?;
        let mut signals = [0; MAX];
        let mut n = 0;
        for &event in &self.events[..self.n] {
            c.emit(event)?;
            if event[3] != self.at || event[4] == 0 {
                continue;
            }
            let mut j = n;
            while j > 0 && signals[j - 1] > event[7] {
                signals[j] = signals[j - 1];
                j -= 1
            }
            signals[j] = event[7];
            n += 1
        }
        c.put(n as u32)?;
        for &x in &signals[..n] {
            c.put(x)?
        }
        Ok(())
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(code == Rule::Conscience, Fault::Unknown)?;
    let mut b = Book::read(c)?;
    let refs = Proposals::read(c)?;
    for &i in &order(b.rows)?[..b.rows.n as usize] {
        b.apply(i, &refs)?
    }
    b.write(c)
}
