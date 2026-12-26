//! Largest remainder allocation in resident order. The score uses
//! incremental utility, so extra portions never count the first unit twice.
use super::*;
use compare::Pref;
impl Offer {
    fn ratio(&self, p: &Part) -> (u32, u32) {
        let product = u64::from(self.price) * u64::from(p.units);
        let denom = u64::from(self.units);
        ((product / denom) as u32, (product % denom) as u32)
    }
    fn share(&self, parts: &[Part], p: &Part) -> u32 {
        let (base, rest) = self.ratio(p);
        let mut ahead = 0;
        let mut extra = self.price;
        for q in parts {
            let (cost, r) = self.ratio(q);
            extra -= cost;
            if r > rest || r == rest && q.person < p.person {
                ahead += 1
            }
        }
        base + u32::from(ahead < extra)
    }
    fn benefits(&self, c: &mut Call, parts: &[Part], prior: &mut [u32; PARTS]) -> Check {
        if self.kind == 2 {
            return c.emit([
                self.id,
                self.op,
                self.kind,
                self.person as u32,
                1,
                self.points,
                self.price,
            ]);
        }
        let rows = &parts[self.first..self.end];
        for p in rows {
            let points = p.gain(prior[p.group]);
            prior[p.group] += p.units;
            c.emit([
                self.id,
                self.op,
                self.kind,
                p.person as u32,
                p.units,
                points,
                self.share(rows, p),
            ])?
        }
        Ok(())
    }
}
impl Budget {
    #[inline(never)]
    pub(super) fn benefits(&self, c: &mut Call, r: Row, mask: u32) -> Check {
        let mut count = 0;
        for (i, t) in self.offers[..self.n].iter().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            count += (t.end - t.first).max(1)
        }
        c.put(count as u32)?;
        let mut previous = [0; PARTS];
        for i in 0..self.n {
            if mask & (1 << i) != 0 {
                self.offers[i].benefits(c, &self.parts, &mut previous)?
            }
        }
        let prefs = |i| Pref::best(r, i);
        c.put(
            (0..PEOPLE as u32)
                .filter(|&p| prefs(p).mask != NONE)
                .count() as u32,
        )?;
        for p in 0..PEOPLE as u32 {
            let pref = prefs(p);
            if pref.mask != NONE {
                c.emit([p, pref.points, pref.mask])?
            }
        }
        Ok(())
    }
}
