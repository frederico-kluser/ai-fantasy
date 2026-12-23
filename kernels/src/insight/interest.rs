use super::Eye;
use crate::{
    motivation,
    people::{WEIGHT, bp},
    verbs::REQUESTS,
};

impl Eye {
    pub(super) fn offers(&self) -> u32 {
        let mut mask = 0;
        for (k, &[_, drive]) in REQUESTS.iter().enumerate() {
            if self.a.get(WEIGHT + drive) >= 7000 {
                mask |= 1 << k
            }
        }
        mask
    }
    pub(super) fn requests(&self, id: u32) -> u32 {
        let w = motivation::weights(self.a);
        let mut first = (0, -1);
        let mut second = (0, -1);
        for (k, weight) in w.into_iter().enumerate() {
            let drive = k as u32;
            let deficit = motivation::maximum(self.a, drive, 1 << id);
            let score = bp(weight, deficit);
            if score > first.1 {
                second = first;
                first = (drive, score)
            } else if score > second.1 {
                second = (drive, score)
            }
        }
        let mut mask = 0;
        for (k, &[drive, _]) in REQUESTS.iter().enumerate() {
            if drive == first.0 || drive == second.0 {
                mask |= 1 << k
            }
        }
        mask
    }
}
