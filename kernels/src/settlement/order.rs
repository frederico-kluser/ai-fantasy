//! Freeze eligibility before building account/resource conflict components.
//! Tie addresses are local to the component with the lowest operation id.
use super::{Check, Fault, MAX, NONE, PENDING, Step};

impl Step {
    fn eligibility(&self, i: usize) -> Result<u64, u32> {
        if self.op(i, 2) == 0 {
            return Err(1);
        }
        if self.op(i, 4) < self.now {
            return Err(2);
        }
        let mut connected = 0;
        for j in 0..self.lines.n {
            let l = |k| self.lines.at(j, k);
            if l(0) as usize != i {
                continue;
            }
            if l(1) == 0 {
                if l(2) == l(3) {
                    return Err(3);
                }
                connected |= 1u64 << l(2) | 1u64 << l(3);
            } else {
                if l(5) < self.now || l(6) <= l(5) {
                    return Err(4);
                }
                if l(2) >= self.caps.n {
                    return Err(5);
                }
                if l(4) > self.caps.at(l(2), 0) {
                    return Err(6);
                }
                connected |= 1u64 << (32 + l(2));
            }
        }
        Ok(connected)
    }
    fn priority(&self, i: usize) -> [u32; 4] {
        [
            NONE - self.op(i, 2),
            NONE - self.op(i, 3),
            self.op(i, 4),
            NONE - self.op(i, 5),
        ]
    }
    fn sort(&self, ids: &mut [usize]) {
        for k in 1..ids.len() {
            let mut j = k;
            while j > 0 && self.priority(ids[j]) < self.priority(ids[j - 1]) {
                ids.swap(j, j - 1);
                j -= 1;
            }
        }
    }
    fn ties(&mut self, group: &mut [usize], anchor: u32) -> Check {
        let mut pos = 0;
        let mut start = 0;
        while start < group.len() {
            let mut end = start + 1;
            while end < group.len() && self.priority(group[end]) == self.priority(group[start]) {
                end += 1
            }
            for j in start..end - 1 {
                let address = [0x40000004 | (pos << 8), 1, anchor, self.now];
                let d = self
                    .key
                    .draw(address, (end - j) as u32, 64)
                    .ok_or(Fault::Rejected)?;
                self.draws[self.draw_count] = [anchor, pos, d.value, d.word, d.attempt];
                self.draw_count += 1;
                group.swap(j, j + d.value as usize);
                pos += 1;
            }
            start = end;
        }
        Ok(())
    }
    fn component(&self, mut mask: u64, owners: &mut [u64; MAX], ids: &mut [usize; MAX]) -> usize {
        loop {
            let prev = mask;
            for &bits in owners.iter() {
                if bits & mask != 0 {
                    mask |= bits
                }
            }
            if mask == prev {
                break;
            }
        }
        let mut n = 0;
        for &i in &self.ordered[..self.count()] {
            if owners[i] & mask != 0 {
                ids[n] = i;
                owners[i] = 0;
                n += 1
            }
        }
        n
    }
    pub(super) fn arbitrate(&mut self) -> Check {
        let mut owners = [0; MAX];
        for (i, bits) in owners.iter_mut().enumerate().take(self.count()) {
            if self.result[i].status != PENDING {
                continue;
            }
            self.cause(i, self.book.effect)?;
            match self.eligibility(i) {
                Ok(resources) => *bits = resources,
                Err(code) => self.result[i].status = code,
            }
        }
        let mut ids = [0; MAX];
        for k in 0..self.count() {
            let i = self.ordered[k];
            if owners[i] == 0 {
                continue;
            }
            let n = self.component(owners[i], &mut owners, &mut ids);
            self.sort(&mut ids[..n]);
            self.ties(&mut ids[..n], self.result[i].id)?;
            for &j in &ids[..n] {
                self.book
                    .attempt(j as u32, self.lines, self.caps, &mut self.result[j])?
            }
        }
        Ok(())
    }
}
