//! Salience is stable. An equally important copy from a later fact wins.
use super::{Eye, MENU, REPAIR, WIDTH};
use crate::{people::WEIGHT, rules::NONE, verbs::ACTS};
type Topic = [u32; 2];
const EMPTY: Topic = [8, NONE];
struct List {
    n: usize,
    rows: [Topic; 10],
}
impl List {
    fn empty() -> Self {
        Self {
            n: 0,
            rows: [EMPTY; 10],
        }
    }
    fn items(&self) -> &[Topic] {
        &self.rows[..self.n]
    }
    #[inline(never)]
    fn add(&mut self, t: Topic) {
        if t[0] == 8 || self.items().contains(&t) {
            return;
        }
        self.rows[self.n] = t;
        self.n += 1;
    }
    #[inline(never)]
    fn write(&self, e: &Eye, k: &mut u32) {
        e.s.put(*k, self.n as u32);
        *k += 1;
        for &[kind, arg] in self.items() {
            e.s.put(*k, kind);
            e.s.put(*k + 1, arg);
            *k += 2
        }
    }
}
#[derive(Default, Clone, Copy)]
struct Best {
    score: u32,
    key: u32,
}
impl Best {
    fn see(&mut self, yes: bool, priority: u32, key: u32) {
        if yes && priority >= self.score {
            self.score = priority;
            self.key = key
        }
    }
    fn topic(self, kind: u32) -> Topic {
        if self.score == 0 {
            EMPTY
        } else {
            [kind, self.key]
        }
    }
}
#[derive(Default)]
struct Facts {
    last: Topic,
    shared: Topic,
    secret: Best,
    charge: Best,
    threat: Best,
    regret: Best,
}
impl Eye {
    fn concerns(&self, i: u32) -> u32 {
        let f = self.s.book.facts;
        if f.at(i, 1) == NONE {
            return 1 << f.at(i, 7);
        }
        let about = if f.at(i, 9) == 0 && f.at(i, 10) < 8 {
            1 << f.at(i, 10)
        } else {
            0
        };
        if f.at(i, 8) != NONE {
            return about | f.at(i, 8);
        }
        self.witnesses().fold(about, |mask, id| {
            mask | ((self.s.direct(id, i) as u32) << id)
        })
    }
    #[inline(never)]
    fn episodes(&self, id: u32) -> Facts {
        let s = self.s;
        let f = s.book.facts;
        let a = self.a.id;
        let mut v = Facts {
            last: EMPTY,
            shared: EMPTY,
            ..Facts::default()
        };
        let mut best = 0;
        for i in 0..f.n {
            let key = f.at(i, 0);
            if f.at(i, 1) != NONE && key >= s.turns.start && s.directed(a, i) {
                v.last = [f.at(i, 9), f.at(i, 10)]
            }
            let m = s.known(a, i);
            if !s.details(m) {
                continue;
            }
            let score = 1 + s.book.copies.at(m, 5);
            let who = self.concerns(i);
            let guilt = s.offenders(m, i);
            let secret = f.at(i, 4) != 0;
            v.secret.see(secret, score, key);
            v.charge.see(guilt & (1 << id) != 0, score, key);
            v.threat.see(secret && guilt & (1 << id) != 0, score, key);
            v.regret
                .see(guilt & (1 << a) != 0 && who & (1 << id) != 0, score, key);
            if score >= best && (who | 1 << f.at(i, 2)) & self.other != 0 {
                best = score;
                let told = s.book.copies.at(m, 2) == 3;
                v.shared = Self::shared_topic(secret, told, key);
            }
        }
        v
    }

    fn shared_topic(secret: bool, told: bool, key: u32) -> Topic {
        let kind = if secret {
            4
        } else if told {
            5
        } else {
            3
        };
        [kind, key]
    }
    fn directed(&self, t: &mut List) {
        if self.other == 0 {
            return;
        }
        for (i, drive) in [5, 6, 7, 14].into_iter().enumerate() {
            if self.a.get(WEIGHT + drive) < 7000 {
                continue;
            }
            let mut max = -1;
            let mut best = 0;
            for who in self.witnesses() {
                let n = self.a.directed(who, i as u32);
                if n > max {
                    best = who;
                    max = n
                }
            }
            t.add([0, best])
        }
    }
    fn associated(&self) -> Topic {
        let t = self.s.book.associations;
        for i in 0..t.n {
            if t.at(i, 0) != self.a.id {
                continue;
            }
            let end = t.at(i, 2);
            if t.at(i, 1) == 1 {
                return [1, end];
            }
            if t.at(i, 1) == 0 && self.s.now.tags & (1 << end) != 0 {
                return [2, end];
            }
        }
        EMPTY
    }
    #[inline(never)]
    fn salient(&self, id: u32, v: &Facts) -> List {
        let mut t = List::empty();
        t.add(v.last);
        self.directed(&mut t);
        t.add(v.shared);
        if id < 8 {
            let mut feeling = 1;
            for i in [4, 6] {
                if self.a.axis(id, i) > self.a.axis(id, feeling) {
                    feeling = i
                }
            }
            if self.a.axis(id, feeling) >= 6000 {
                t.add([6, 10 + feeling])
            }
            t.add([0, id])
        }
        t.add(self.associated());
        t.add([7, NONE]);
        t
    }
    fn fits(&self, act: u32, [kind, key]: Topic) -> bool {
        if ACTS[act as usize][5] & (1 << kind) == 0 {
            return false;
        }
        if act != 3 || !(3..=5).contains(&kind) {
            return true;
        }
        let i = self.s.book.index(key);
        i != NONE && self.s.details(self.s.known(self.a.id, i))
    }
    fn apology(&self, id: u32, v: &Facts) -> Topic {
        if self.s.get(REPAIR + 1) == id && self.s.get(REPAIR + 4) != 4 {
            [3, self.s.get(REPAIR)]
        } else if v.regret.score == 0 {
            [0, id]
        } else {
            v.regret.topic(3)
        }
    }
    #[inline(never)]
    fn filter(&self, act: u32, id: u32, v: &Facts, salient: &List) -> List {
        let mut out = List::empty();
        match act {
            6 => out.add(v.charge.topic(3)),
            9 if id != 8 => out.add(self.apology(id, v)),
            10 if id != 8 => {
                out.add([0, id]);
                out.add(v.threat.topic(4))
            }
            1..=5 => {
                for &t in salient.items() {
                    if self.fits(act, t) {
                        out.add(t)
                    }
                    if out.n == 4 {
                        break;
                    }
                }
                if act == 3 {
                    out.add(v.secret.topic(4))
                }
            }
            _ => (),
        }
        out
    }
    pub(super) fn topics(self, id: u32) {
        let start = MENU + WIDTH * id;
        let who = if id < 8 { id } else { NONE };
        let request = if id < 8 { self.requests(id) } else { 0 };
        self.store(start + 1, [who, request]);
        let v = self.episodes(id);
        let salient = self.salient(id, &v);
        let mut k = start + 3;
        salient.write(&self, &mut k);
        for act in [1, 2, 3, 4, 5, 6, 9, 10] {
            self.filter(act, id, &v, &salient).write(&self, &mut k)
        }
        assert!(k <= start + WIDTH);
        self.s.put(start, k - start - 1)
    }
}
