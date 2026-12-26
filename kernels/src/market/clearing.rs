//! Only exact ties use random priority, in ascending order of the
//! smallest ID of each tied group. Every match receives one price.
use super::*;
impl Auction {
    fn shuffle(&mut self, group: &mut [u32]) -> Check {
        for i in (1..group.len()).rev() {
            let pos = self.draw_count;
            require(self.terms.round < 1 << 24, Fault::Rejected)?;
            let counter = [
                0x40000004 | ((pos as u32) << 8),
                (self.terms.round << 8) | 63,
                self.terms.place,
                self.terms.at,
            ];
            let bound = (i + 1) as u32;
            let r = self
                .terms
                .key
                .draw(counter, bound, 64)
                .ok_or(Fault::Rejected)?;
            group.swap(i, r.value as usize);
            self.draws[pos] = [bound, r.word, r.attempt, r.value];
            self.draw_count += 1;
        }
        for (k, &j) in group.iter().enumerate() {
            self.ranks[j as usize] = k as u32
        }
        Ok(())
    }
    fn priorities(&mut self) -> Check {
        let mut pending = self.held;
        for k in 0..self.orders.n as usize {
            let i = self.order[k];
            if pending & (1 << i) == 0 {
                continue;
            }
            let equal = |p| (self.get(p, 1), self.get(p, 4), self.get(p, 6));
            let mut group = [0; CAP];
            let mut n = 0;
            for &j in &self.order[k..self.orders.n as usize] {
                if pending & (1 << j) != 0 && equal(i) == equal(j) {
                    group[n] = j;
                    n += 1;
                    pending &= !(1 << j)
                }
            }
            self.shuffle(&mut group[..n])?
        }
        Ok(())
    }
    fn priority(&self, k: u32) -> (u32, u32, u32) {
        let limit = self.get(k, 4);
        let price = if self.get(k, 1) == 0 {
            14 - limit
        } else {
            limit
        };
        (price, self.get(k, 6), self.ranks[k as usize])
    }
    fn side(&self, side: u32, group: &mut [u32; CAP]) -> usize {
        let mut n = 0;
        for i in 0..self.orders.n {
            if self.held & (1 << i) == 0 || self.get(i, 1) != side {
                continue;
            }
            let mut k = n;
            let key = self.priority(i);
            while k > 0 && self.priority(group[k - 1]) > key {
                group[k] = group[k - 1];
                k -= 1
            }
            group[k] = i;
            n += 1;
        }
        n
    }
    fn price(&self, buyer: u32, seller: u32) -> Option<u32> {
        let (bid, ask) = (self.get(buyer, 4), self.get(seller, 4));
        if ask > bid {
            return None;
        }
        if self.terms.pricing == 1 {
            return (ask..=bid)
                .contains(&self.terms.advertised)
                .then_some(self.terms.advertised);
        }
        let extra = u32::from(self.terms.pricing == 2 && self.terms.round.is_multiple_of(2));
        Some(ask + (bid - ask + extra) / 2)
    }
    pub(super) fn authorize(&mut self) -> Check {
        self.priorities()?;
        let (mut bids, mut asks) = ([0; CAP], [0; CAP]);
        let pairs = self.side(0, &mut bids).min(self.side(1, &mut asks));
        for k in 0..pairs {
            let Some(price) = self.price(bids[k], asks[k]) else {
                break;
            };
            self.price = price;
            self.matches[k] = [bids[k], asks[k]];
            self.count += 1
        }
        Ok(())
    }
}
