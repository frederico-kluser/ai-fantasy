//! Term, cause, window, selected task, warning and all previous
//! violations at the proposal cut must agree with the personal record.
use super::*;
#[derive(Clone, Copy)]
struct Receipt {
    data: [u32; 15],
    past: List,
}
impl Receipt {
    fn supports(&self, b: &Book, i: u32) -> bool {
        let p = self.data;
        p[..5] == b.word && p[7] == b.rows.at(i, 5) && p[5] <= b.rows.at(i, 1)
    }
    fn evidence(&self, b: &Book, i: u32) -> Check {
        let p = self.data;
        require(p[8] == 1 && p[6] > b.rows.at(i, 1), Fault::Denied)?;
        require(
            p[9] == 0 && p[10] == b.rows.at(i, 6) && p[11] != NONE && p[11] == p[12],
            Fault::Denied,
        )?;
        require(b.threat(p[5]) == [p[13], p[14]], Fault::Denied)?;
        let mut j = 0;
        for event in &b.events[..b.n] {
            if event[3] > p[5] {
                break;
            }
            require(
                j < self.past.n && (0..7).all(|k| self.past.at(j, k) == event[k as usize]),
                Fault::Denied,
            )?;
            j += 1;
        }
        require(j == self.past.n, Fault::Denied)
    }
}
pub(super) struct Proposals([Option<Receipt>; MAX]);
impl Proposals {
    pub fn read(c: &mut Call) -> Check<Self> {
        let n = c.range(0, MAX as u32)?;
        let mut rows = [None; MAX];
        for slot in &mut rows[..n as usize] {
            let mut data = [0; 15];
            for v in &mut data {
                *v = c.next()?
            }
            *slot = Some(Receipt {
                data,
                past: c.table(7)?,
            });
        }
        Ok(Self(rows))
    }
    pub fn check(&self, b: &Book, i: u32) -> Check {
        let mut prior = None;
        for row in self.0.iter().flatten() {
            if !row.supports(b, i) {
                continue;
            }
            require(prior.is_none_or(|v| v == row.data), Fault::Denied)?;
            row.evidence(b, i)?;
            prior = Some(row.data)
        }
        require(prior.is_some(), Fault::Denied)
    }
}
