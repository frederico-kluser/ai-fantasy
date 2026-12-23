//! A failed query retains its expansion cost and drops partial answers.
use super::*;
#[derive(Default, Clone, Copy)]
struct Query {
    row: u32,
    kind: u32,
    cost: u32,
    reason: u32,
    result: Estimates,
}
impl Query {
    fn write(self, c: &mut Call) -> Check {
        let uncertain = self.reason != 0 || self.result.uncertain();
        c.emit([
            self.row,
            self.kind,
            self.reason,
            u32::from(uncertain),
            self.cost,
        ])?;
        self.result.write(c)?;
        if self.kind == 1 && self.reason == 0 {
            c.emit([2, 0, self.result.story, 1, NONE])
        } else {
            c.put(0)
        }
    }
}
fn explore(v: View, p: Person, path: u32, b: &mut Budget) -> Attempt<Estimates> {
    let kind = path >> 30;
    if kind != 0 {
        b.take(1)?
    }
    if kind == 2 {
        return Ok(Estimates::default());
    }
    let answers = v.follow(p, path, b)?;
    if kind == 1 {
        b.take(2)?;
        b.take(2)?
    }
    Ok(answers)
}
fn query(v: View, p: Person, id: u32, path: u32, b: &mut Budget) -> Check<Query> {
    let kind = path >> 30;
    let n = path_len(path)?;
    require(kind < 3 && (kind == 2) == (n == 0), Fault::Invalid)?;
    require(
        n == 0 || (path & 1023).wrapping_sub(1) != p.id,
        Fault::Invalid,
    )?;
    let before = b.used();
    let mut q = Query {
        row: id,
        kind,
        ..Query::default()
    };
    match explore(v, p, path, b) {
        Ok(answer) => q.result = answer,
        Err(why) => {
            b.discarded += 1;
            q.reason = why
        }
    }
    q.cost = b.used() - before;
    Ok(q)
}
fn observed(c: &mut Call, v: View, reason: u32) -> Check {
    let mut pending = (1u32 << v.cues.n) - 1;
    let mut groups = [[0; 2]; 16];
    let mut n = 0;
    while pending != 0 {
        let first = (0..v.cues.n)
            .filter(|i| pending & (1 << i) != 0)
            .map(|i| v.get(i, 0))
            .min()
            .ok_or(Fault::Missing)?;
        let prior = pending;
        for i in 0..v.cues.n {
            if v.get(i, 0) == first {
                pending &= !(1 << i)
            }
        }
        groups[n] = [first, (prior ^ pending).count_ones()];
        n += 1
    }
    c.emit([v.accepted, reason, n as u32])?;
    for &row in &groups[..n] {
        c.emit(row)?
    }
    Ok(())
}
fn order(rows: List) -> Check<[u32; 64]> {
    require((1..=LIMIT).contains(&rows.n), Fault::Invalid)?;
    let mut order = [0; 64];
    for i in 0..rows.n {
        let id = rows.at(i, 0);
        let mut j = i as usize;
        while j > 0 && rows.at(order[j - 1], 0) > id {
            order[j] = order[j - 1];
            j -= 1
        }
        require(j == 0 || id != rows.at(order[j - 1], 0), Fault::Invalid)?;
        order[j] = i
    }
    Ok(order)
}
pub(super) fn run(c: &mut Call) -> Check {
    let (id, t) = (c.next()?, c.next()?);
    require(c.next()? > 0, Fault::Invalid)?;
    let person = Person::read(c, id, t)?;
    let (accepted, reason) = (c.next()?, c.range(0, 5)?);
    let v = View {
        topic: 0,
        cues: c.table(6)?,
        accepted,
    };
    v.validate(t)?;
    let l = c.table(2)?;
    let offset = c.next()?;
    let order = order(l)?;
    require(offset < l.n, Fault::Range)?;
    let mut b = Budget::new(person.limit);
    let mut page = [Query::default(); 8];
    for (k, &i) in order[..l.n as usize].iter().enumerate() {
        let q = query(v, person, l.at(i, 0), l.at(i, 1), &mut b)?;
        let j = (k as u32).wrapping_sub(offset);
        if j < 8 {
            page[j as usize] = q
        }
    }
    c.put(person.depth)?;
    b.write(c)?;
    observed(c, v, reason)?;
    let n = (l.n - offset).min(8);
    c.put(n)?;
    for q in &page[..n as usize] {
        q.write(c)?
    }
    Ok(())
}
