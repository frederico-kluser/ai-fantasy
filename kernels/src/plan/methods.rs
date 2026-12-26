//! Follow at most three steps from a repertoire of six methods.
//! Missing, ambiguous and cyclic continuations have different diagnoses.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Owner {
    pub id: u32,
    pub at: u32,
    pub account: u32,
    pub coin: u32,
}
impl Owner {
    fn gate(&self, l: List, i: u32) -> Check {
        let (topic, v, path, loss) = (l.at(i, 3), l.at(i, 4), l.at(i, 5), l.at(i, 6) as i32);
        if topic == 0 {
            return require(v == 0 && path == 0 && loss == 0, Fault::Invalid);
        }
        require(
            v != 0 && path >> 30 == 0 && (-10000..=0).contains(&loss),
            Fault::Invalid,
        )?;
        let mut word = path;
        while word != 0 {
            require(word & 1023 != 0, Fault::Invalid)?;
            word >>= 10
        }
        require(path == 0 || (path & 1023) - 1 != self.id, Fault::Invalid)
    }
    pub fn validate(&self, l: List) -> Check {
        require(l.n <= 6, Fault::Invalid)?;
        for i in 0..l.n {
            let v = |k| l.at(i, k);
            require(
                v(0) > 0 && v(1) > 0 && (v(2) as i32).unsigned_abs() <= 10000,
                Fault::Invalid,
            )?;
            require(
                v(9) != self.coin && v(10) == self.id && v(11) <= self.at,
                Fault::Invalid,
            )?;
            require((12..=15).all(|k| v(k) > 0), Fault::Invalid)?;
            require(
                (v(7) == 0) == (v(8) == NONE) && v(8) != self.account,
                Fault::Invalid,
            )?;
            require(!(0..i).any(|j| l.at(j, 0) == v(0)), Fault::Invalid)?;
            self.gate(l, i)?
        }
        Ok(())
    }
}
struct Review {
    cash: u32,
    until: u32,
    tools: List,
    failed: u32,
    when: u32,
    methods: List,
}
struct Offer {
    source: u32,
    id: u32,
    seconds: u32,
    price: u32,
    reason: u32,
    score: u32,
    goals: List,
}
impl Offer {
    fn read(c: &mut Call) -> Check<Self> {
        Ok(Self {
            source: c.range(0, 4)?,
            id: c.next()?,
            seconds: c.next()?,
            price: c.next()?,
            reason: c.next()?,
            score: c.next()?,
            goals: c.table(2)?,
        })
    }
}
#[derive(Default)]
struct Path {
    ids: [u32; 3],
    n: usize,
    deadline: u32,
    project: bool,
}
impl Review {
    fn read(c: &mut Call) -> Check<Self> {
        let (id, at, until) = (c.next()?, c.next()?, c.next()?);
        let owner = Owner {
            id,
            at,
            account: c.next()?,
            coin: c.next()?,
        };
        let cash = c.next()?;
        require(
            c.next()? == id && c.next()? <= at && c.next()? == 0,
            Fault::Denied,
        )?;
        let (when, failed) = (c.next()?, c.next()?);
        let tools = c.table(1)?;
        require(tools.n <= 6, Fault::Invalid)?;
        for i in 0..tools.n {
            require(
                !(0..i).any(|j| tools.at(j, 0) == tools.at(i, 0)),
                Fault::Invalid,
            )?
        }
        let methods = c.table(16)?;
        owner.validate(methods)?;
        Ok(Self {
            until,
            cash,
            tools,
            when,
            failed,
            methods,
        })
    }
    fn follow(&self, i: u32, path: &mut Path) -> Result<(), u32> {
        let l = self.methods;
        let mut current = i;
        loop {
            let id = l.at(current, 0);
            if path.ids[..path.n].contains(&id) {
                return Err(6);
            }
            path.ids[path.n] = id;
            path.n += 1;
            let grant = l.at(current, 15);
            if grant == NONE {
                break;
            }
            if path.n == 3 {
                return Err(3);
            }
            let mut options =
                (0..l.n).filter(|&j| l.at(j, 13) == l.at(i, 13) && l.at(j, 14) == grant);
            current = options.next().ok_or(4u32)?;
            if options.next().is_some() {
                return Err(5);
            }
        }
        path.project = path.n != 1 || l.at(i, 2) != 0 || l.at(i, 3) != 0;
        Ok(())
    }
    fn affordable(&self, path: &Path) -> Result<(), u32> {
        let mut price = 0;
        let l = self.methods;
        for &id in &path.ids[..path.n] {
            let i = (0..l.n).find(|&i| l.at(i, 0) == id).ok_or(1u32)?;
            if self.failed == id && l.at(i, 11) <= self.when {
                return Err(7);
            }
            let tool = l.at(i, 9);
            if tool != NONE && !(0..self.tools.n).any(|j| self.tools.at(j, 0) == tool) {
                return Err(8);
            }
            price += u64::from(l.at(i, 7))
        }
        if price > u64::from(self.cash) {
            return Err(9);
        }
        Ok(())
    }
    fn link(&self, r: &Offer) -> Result<Path, u32> {
        if r.reason != 0 {
            return Err(r.reason);
        }
        let mut path = Path {
            deadline: self.until,
            ..Path::default()
        };
        if r.source != 0 {
            return Ok(path);
        }
        let l = self.methods;
        let i = (0..l.n).find(|&i| l.at(i, 0) == r.id).ok_or(1u32)?;
        if l.at(i, 14) != NONE || l.at(i, 1) != r.seconds || l.at(i, 7) != r.price {
            return Err(2);
        }
        let mut serves = false;
        for j in 0..r.goals.n {
            serves |= r.goals.at(j, 0) == l.at(i, 13);
            path.deadline = path.deadline.min(r.goals.at(j, 1))
        }
        if !serves {
            return Err(2);
        }
        self.follow(i, &mut path)?;
        self.affordable(&path)?;
        Ok(path)
    }
    fn write(&self, c: &mut Call, r: &Offer) -> Check {
        let path = match self.link(r) {
            Ok(value) => value,
            Err(reason) => return c.emit([r.source, r.id, reason, EMPTY, self.until, 0, 0]),
        };
        c.emit([
            r.source,
            r.id,
            0,
            r.score,
            path.deadline,
            u32::from(path.project),
            path.n as u32,
        ])?;
        for &id in &path.ids[..path.n] {
            c.put(id)?
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let review = Review::read(c)?;
    let n = c.range(0, 32)?;
    let mut rows: [Option<Offer>; 32] = [const { None }; 32];
    let mut len = 0;
    for _ in 0..n {
        let row = Offer::read(c)?;
        if !matches!(row.source, 1 | 2) {
            rows[len] = Some(row);
            len += 1
        }
    }
    c.put(len as u32)?;
    for row in rows.iter().flatten() {
        review.write(c, row)?
    }
    Ok(())
}
