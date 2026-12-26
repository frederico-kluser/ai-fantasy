//! Integer logit table v1. A bounded support makes every draw exact.
use super::*;
const fn make_table() -> [u32; 257] {
    let mut table = [0; 257];
    let mut units = 1_000_000_000u64;
    let mut i = 0;
    while i < table.len() {
        let scaled = (units + 500) / 1000;
        table[i] = if scaled == 0 { 1 } else { scaled as u32 };
        units = (units * 939413 + 500000) / 1000000;
        i += 1
    }
    table
}
static TABLE: [u32; 257] = make_table();
pub(super) fn scale(n: u32) -> u32 {
    ((1u32 << 31) / n).min(10000)
}
pub(super) struct Distribution {
    pub temperature: u32,
    pub overflow: u32,
    pub best: usize,
    pub mass: u32,
}
fn weight(gap: i64, t: u32, n: usize) -> u32 {
    if n > 32 {
        return if gap == 0 { scale(n as u32) } else { 0 };
    }
    let i = gap * 16 / i64::from(t);
    TABLE.get(i as usize).copied().unwrap_or(1)
}
impl Distribution {
    pub fn build(rows: &mut [[u32; 3]], wait: usize, speed: u32, paralysis: u32) -> Check<Self> {
        require(wait < rows.len(), Fault::Denied)?;
        let temperature = 1 << (speed * 5 / 10000).min(4);
        let n = rows.len();
        let overflow = n.saturating_sub(32) as u32;
        let mut best = 0;
        for i in 1..n {
            if rows[i][0] as i32 > rows[best][0] as i32 {
                best = i
            }
        }
        let peak = i64::from(rows[best][0] as i32);
        let (mut mass, mut transfer) = (0, 0);
        for (i, row) in rows.iter_mut().enumerate() {
            row[1] = weight(peak - i64::from(row[0] as i32), temperature, n);
            let share = if i == wait {
                0
            } else {
                (u64::from(row[1]) * u64::from(paralysis) / 10000) as u32
            };
            transfer += share;
            row[2] = row[1] - share;
            mass += row[1];
        }
        rows[wait][2] += transfer;
        Ok(Self {
            temperature,
            overflow,
            best,
            mass,
        })
    }
    pub fn select(&self, rows: &[[u32; 3]], p: &Policy) -> Check<(usize, u32, u32)> {
        let counter = [0x40000001, p.cause << 8 | 84, p.owner, p.at];
        let drawn = p.key.draw(counter, self.mass, 64).ok_or(Fault::Rejected)?;
        let mut through = 0;
        for (i, row) in rows.iter().enumerate() {
            through += row[2];
            if drawn.value < through {
                return Ok((i, drawn.word, drawn.attempt));
            }
        }
        Err(Fault::Rejected)
    }
}
pub(super) fn weigh(c: &mut Call) -> Check {
    let (speed, paralysis, wait) = (c.range(0, 10000)?, c.range(0, 10000)?, c.next()?);
    let l = c.table(1)?;
    let mut rows = [[0; 3]; 108];
    let n = l.n as usize;
    require(n <= rows.len(), Fault::Capacity)?;
    for (i, row) in rows[..n].iter_mut().enumerate() {
        row[0] = l.at(i as u32, 0)
    }
    let d = Distribution::build(&mut rows[..n], wait as usize, speed, paralysis)?;
    c.emit([d.temperature, d.overflow, d.best as u32, l.n])?;
    for row in &rows[..n] {
        c.emit([row[1], row[2]])?
    }
    Ok(())
}
