//! Retain only observed fields. A loan additionally requires a posted
//! line, its obligation, both holders and the same calendar revision.
use super::*;
struct Record {
    fact: u32,
    at: u32,
    author: u32,
    group: u32,
    targets: List,
    spoken: [u32; 9],
    copies: List,
}
impl Record {
    fn read(c: &mut Call) -> Check<Self> {
        let [_, fact, at, author] = fixed(c)?;
        let (group, targets) = (c.range(0, 1)?, c.table(1)?);
        let spoken = fixed(c)?;
        let _private: [u32; 7] = fixed(c)?;
        let [_legacy, signed] = fixed(c)?;
        let t = c.table(9)?;
        require(t.n <= 8 && targets.n <= 8, Fault::Invalid)?;
        for j in 0..t.n {
            let id = 5 + 2 * j;
            let p = t.at(j, 4);
            require(t.at(j, 0) == id && t.at(j, 5) == id + 1, Fault::Invalid)?;
            require(j == 0 || t.at(j - 1, 1) < t.at(j, 1), Fault::Invalid)?;
            require(matches!(p, 0..=2 | 4) && t.at(j, 3) >= at, Fault::Invalid)?;
            require(t.at(j, 8) <= signed && signed <= 1, Fault::Invalid)?;
        }
        Ok(Self {
            fact,
            at,
            author,
            group,
            targets,
            spoken,
            copies: t,
        })
    }
    fn direct(&self) -> Check<u32> {
        require(
            self.author != NONE && self.group == 0 && self.targets.n == 1,
            Fault::Denied,
        )?;
        let partner = self.targets.at(0, 0);
        let t = self.copies;
        require(
            (0..t.n).any(|i| t.at(i, 1) == partner && t.at(i, 4) == 0),
            Fault::Denied,
        )?;
        Ok(partner)
    }
}
pub(super) fn view(c: &mut Call) -> Check {
    let r = Record::read(c)?;
    let [reader, cut] = fixed(c)?;
    let t = r.copies;
    let Some(i) = (0..t.n).find(|&i| t.at(i, 1) == reader && t.at(i, 3) <= cut) else {
        return c.put(0);
    };
    c.emit([1, t.at(i, 3), r.author, r.group])?;
    write(c, r.targets)?;
    let p = t.at(i, 4);
    let complete = matches!(p, 0 | 4);
    let present = complete && t.at(i, 6) == 2;
    let tone = if complete { t.at(i, 7) } else { NONE };
    c.emit([p, t.at(i, 8), tone, u32::from(present)])?;
    if present {
        c.emit(r.spoken)?
    }
    Ok(())
}
fn matching(t: List, id: u32) -> Check<u32> {
    let mut rows = (0..t.n).filter(|&i| t.at(i, 0) == id);
    let selected = rows.next().ok_or(Fault::Denied)?;
    require(rows.next().is_none(), Fault::Denied)?;
    Ok(selected)
}
fn holder(t: List, homes: List, account: u32, resident: u32) -> Check {
    let i = matching(t, account)?;
    let owner = t.at(i, 2);
    match t.at(i, 1) {
        0 => require(
            homes.at(matching(homes, resident)?, 1) == owner,
            Fault::Denied,
        ),
        1 => require(resident == owner, Fault::Denied),
        _ => Err(Fault::Denied),
    }
}
pub(super) fn loan(c: &mut Call) -> Check {
    let r = Record::read(c)?;
    let [op, cut, cal, version] = fixed(c)?;
    require(cal == version, Fault::Denied)?;
    let (people, homes, lines, debts) = (c.table(3)?, c.table(2)?, c.table(7)?, c.table(8)?);
    let partner = r.direct()?;
    let [_, act, _, _, _, kind, res, qty, days] = r.spoken;
    let (lender, borrower) = match act {
        7 => (partner, r.author),
        8 => (r.author, partner),
        _ => return Err(Fault::Denied),
    };
    require(kind == 0 && qty > 0 && days > 0, Fault::Denied)?;
    let i = matching(lines, op)?;
    let line = |k| lines.at(i, k);
    let (at, debt, from, to) = (line(1), line(2), line(3), line(4));
    require(
        at >= r.at && at <= cut && line(5) == res && line(6) == qty,
        Fault::Denied,
    )?;
    let j = matching(debts, debt)?;
    let due = (u64::from(at / 86400) + u64::from(days)) * 86400;
    let deadline = u32::try_from(due).map_err(|_| Fault::Denied)?;
    let expected = [debt, at, from, to, res, qty, r.fact, deadline];
    require(
        (0..8).all(|k| expected[k as usize] == debts.at(j, k)),
        Fault::Denied,
    )?;
    holder(people, homes, from, lender)?;
    holder(people, homes, to, borrower)?;
    c.emit([op, at, deadline, from, to, qty, res, debt])
}
