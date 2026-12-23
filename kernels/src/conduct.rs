//! Signals in response to conduct. Both the standalone trajectory and
//! the social action must evaluate the same pre-action circumstances.
use crate::{
    people::*,
    rules::{Check, Fault, List, NONE, require},
};
pub(crate) const ABSENT: i32 = -10001;
type Signals = [i32; 10];
#[derive(Clone, Copy)]
pub(crate) struct Conduct {
    pub act: u32,
    pub tone: u32,
    pub object: u32,
    pub flags: u32,
    pub fear: u32,
    pub anger: u32,
    pub threat: u32,
    pub given: i32,
    pub received: i32,
}
impl Conduct {
    pub fn read(t: List, i: u32) -> Check<Self> {
        let x = |j| t.at(i, j);
        let object = x(3);
        require(
            x(1) < 20 && x(2) < 6 && (object == NONE || object < 9),
            Fault::Range,
        )?;
        require(
            x(4) < 32 && x(5) <= 10000 && x(6) <= 10000 && x(7) <= 10000,
            Fault::Range,
        )?;
        Ok(Self {
            act: x(1),
            tone: x(2),
            object,
            flags: x(4),
            fear: x(5),
            anger: x(6),
            threat: x(7),
            given: x(8) as i32,
            received: x(9) as i32,
        })
    }
    fn baseline(self, v: &mut Signals) {
        match (self.act, self.tone) {
            (6 | 10, 5) => {
                v[2] = 10000;
                v[0] = 5000;
                v[5] = -5000
            }
            (5, 2) => v[8] = 10000,
            (4 | 19, 3) => v[9] = 10000,
            (8, _) if self.object == 8 => v[9] = 10000,
            (9, _) => {
                v[6] = -10000;
                v[5] = 5000
            }
            (12, 5) => {
                v[6] = 5000;
                v[2] = 5000
            }
            (0 | 1, 0) => {
                v[3] = 5000;
                v[5] = 5000
            }
            (8, _) if self.object == 0 => v[5] = 10000,
            _ => (),
        }
    }
    pub fn signals(self) -> Signals {
        let mut v = [ABSENT; 10];
        self.baseline(&mut v);
        let mut add = |k: usize, increment: i32| {
            v[k] = bipolar(if v[k] == ABSENT {
                increment
            } else {
                v[k] + increment
            })
        };
        if self.flags & 1 != 0 {
            add(7, -10000)
        }
        if self.flags & 4 != 0 {
            add(7, -5000);
            add(5, -5000)
        }
        if self.avoids() {
            add(3, -5000);
            add(0, -5000)
        }
        if self.flags & 8 != 0 {
            add(4, -5000)
        }
        if self.control() {
            add(4, 10000)
        }
        if matches!(self.act, 13 | 18) && self.threat >= 6000 {
            add(0, -10000)
        }
        v
    }
    fn avoids(self) -> bool {
        (self.act == 14 && self.flags & 2 != 0) || (self.act == 17 && self.fear >= 5000)
    }
    fn control(self) -> bool {
        self.tone != 5
            && self.anger >= 7000
            && self.flags & 16 != 0
            && self.given >= 0
            && self.received <= -2
    }
}
