//! Select rows in catalog order. On equal magnitudes the first
//! valence wins, including a secret that compromises its subject.
use super::{Event, catalog::*};
use crate::{people::Actor, utterance::sincerity};

pub(super) struct Table {
    pub n: usize,
    pub rows: [Row; 4],
    pub value: i32,
}
impl Table {
    fn push(&mut self, row: Row) {
        if row.0.abs() > self.value.abs() {
            self.value = row.0
        }
        self.rows[self.n] = row;
        self.n += 1
    }
    fn accept(&mut self, event: &Event) {
        let b = event.answer;
        if b.band > 2 {
            return;
        }
        self.push([ENTHUSIASTIC, ACCEPT, PARTIAL][b.band as usize]);
        match b.act {
            7 => {
                self.push(REQUEST_GRANTED);
                if b.band == 0 {
                    self.push(EXTRA_JOY)
                }
            }
            8 => {
                self.push(OFFER_TAKEN);
                if b.material() {
                    self.push(OFFER_MATERIAL)
                }
            }
            9 => self.push(APOLOGY_TAKEN),
            10 => self.push(THREAT_OBEYED),
            _ => (),
        }
    }
    fn reject(&mut self, event: &Event) {
        let b = event.answer;
        if matches!(b.band, 3 | 4) {
            self.push(REFUSE);
            if b.act == 8 {
                self.push(REFUSE_OFFER)
            }
            if b.band == 4 {
                self.push(REFUSE_HARD)
            }
        }
        if b.act == 2 {
            self.push(DECLINE_QUESTION)
        }
        if b.act == 6 {
            self.push(DENY_ACCUSATION)
        }
    }
    fn tell(&mut self, v: &View) {
        if v.new_fact {
            self.push(TELL_NEW)
        }
        if v.secret {
            self.push(TELL_SECRET)
        }
        if v.bad {
            self.push(TELL_BAD)
        }
        if self.n == 0 {
            self.push(if v.interest { TELL_INTEREST } else { TELL_DULL })
        }
    }
    fn talk(&mut self, act: u32, v: &View) {
        match act {
            0 => self.push(GREET),
            1 => self.push(if v.interest { CHAT_INTEREST } else { CHAT_DULL }),
            2 => {
                self.push(ASK);
                if v.bad {
                    self.push(ASK_BAD)
                }
            }
            3 => self.tell(v),
            4 => self.push(PRAISE),
            5 => self.push(if v.tone == 2 && v.fond >= 5000 {
                TEASE_FOND
            } else {
                TEASE_MEAN
            }),
            _ => {
                self.push(ACCUSE);
                if v.guilty {
                    self.push(ACCUSE_TRUE)
                }
            }
        }
    }
    fn requests(&mut self, e: &Event, v: &View) {
        match e.label.act {
            7 => self.push(REQUEST),
            8 => self.push(if v.sincere {
                OFFER_ACCEPTED
            } else {
                OFFER_DISTRUSTED
            }),
            9 => self.push(if v.sincere {
                APOLOGY
            } else {
                APOLOGY_DISTRUSTED
            }),
            10 => self.push(THREAT),
            11 if e.answer.creditor == v.subject => self.accept(e),
            12 if e.answer.creditor == v.subject => self.reject(e),
            _ => (),
        }
    }
    fn approach(&mut self, v: &View) {
        self.push(APPROACH);
        let fond = v.fond.max(v.attraction) >= 6000;
        if fond {
            self.push(APPROACH_FOND)
        }
        if v.feared {
            self.push(APPROACH_FEARED)
        }
        if v.feared && !fond {
            self.push(APPROACH_BAD)
        }
    }
    fn presence(&mut self, act: u32, v: &View) {
        match act {
            13 => {
                self.push(FAREWELL);
                if v.fond >= 6000 {
                    self.push(FAREWELL_DEAR)
                }
            }
            15 => self.push(MOVE),
            16 => self.approach(v),
            17 => {
                self.push(WITHDRAW);
                if v.fond >= 6000 {
                    self.push(WITHDRAW_DEAR)
                }
            }
            18 => self.push(LEAVE),
            19 => self.push(v.touch()),
            _ => (),
        }
    }
}
pub(super) struct View {
    pub subject: u32,
    pub tone: u32,
    pub fond: i32,
    pub attraction: i32,
    pub new_fact: bool,
    interest: bool,
    secret: bool,
    bad: bool,
    guilty: bool,
    sincere: bool,
    feared: bool,
}
impl View {
    #[inline(never)]
    pub fn read(e: &Event, a: Actor, subject: u32, tone: u32) -> Self {
        let [new_fact, bad, guilty] = e.context(a.id, subject);
        let id = e.author.id;
        Self {
            subject,
            tone,
            new_fact,
            bad,
            guilty,
            fond: a.axis(id, 1),
            attraction: a.axis(id, 4),
            interest: e.interested(a),
            secret: e.label.topic.kind == 4,
            sincere: sincerity(a, id) >= 5000,
            feared: a.axis(id, 5) >= 5000,
        }
    }
    fn touch(&self) -> Row {
        match self.tone {
            0 if self.fond >= 4000 => TOUCH_WARM,
            0 => TOUCH_COLD,
            1 => TOUCH,
            2 if self.fond >= 5000 => TOUCH_PLAY,
            2 => TOUCH_RUDE,
            3 if self.attraction >= 5000 => TOUCH_WANTED,
            3 => TOUCH_UNWANTED,
            4 => TOUCH_IRONIC,
            _ => TOUCH_AGGRESSIVE,
        }
    }
    #[inline(never)]
    pub fn rows(&self, e: &Event) -> Table {
        let mut t = Table {
            n: 0,
            rows: [ASK; 4],
            value: 0,
        };
        let act = e.label.act;
        match act {
            0..=6 => t.talk(act, self),
            7..=12 => t.requests(e, self),
            _ => t.presence(act, self),
        }
        t
    }
}
