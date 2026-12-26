//! Same canonical UTF-8 integer JSON and FNV-1a order as TEM-04. Emit
//! directly into the fingerprint, without allocating a JSON document.
use super::{List, NONE};

use crate::rules::Encoder;
impl Encoder {
    fn opt(&mut self, value: u32) {
        if value == NONE {
            self.text(b"null")
        } else {
            self.number(value)
        }
    }
    fn line(&mut self, lines: List, i: u32) {
        let v = |k| lines.at(i, k);
        if v(1) == 0 {
            self.text(br#"{"amount":"#);
            self.number(v(4));
            self.text(br#","from":"#);
            self.number(v(2));
            self.text(br#","kind":"TRANSFER","to":"#);
            self.number(v(3))
        } else {
            self.text(br#"{"end":"#);
            self.number(v(6));
            self.text(br#","holder":"#);
            self.number(v(3));
            self.text(br#","kind":"RESERVE","quantity":"#);
            self.number(v(4));
            self.text(br#","resource":"#);
            self.number(v(2));
            self.text(br#","start":"#);
            self.number(v(5))
        }
        self.byte(b'}')
    }
    fn intention(&mut self, q: List, i: u32, lines: List) {
        let v = |k| q.at(i, k);
        self.text(br#"{"cause":"#);
        self.opt(v(6));
        self.text(br#","deadline":"#);
        self.opt(v(4));
        self.text(br#","kind":"INTENTION","lines":["#);
        let mut first = true;
        for j in 0..lines.n {
            if lines.at(j, 0) != i {
                continue;
            }
            if !first {
                self.byte(b',')
            }
            first = false;
            self.line(lines, j);
        }
        self.text(br#"],"right":"#);
        self.number(v(2));
        self.text(br#","urgency":"#);
        self.number(v(3));
        self.text(br#","waiting":"#);
        self.number(v(5));
        self.byte(b'}')
    }
}

#[inline(never)]
pub(super) fn of(q: List, i: u32, lines: List) -> u64 {
    let v = |k| q.at(i, k);
    let mut e = Encoder(0xcbf29ce484222325);
    match v(0) {
        0 => {
            e.text(br#"{"account":"#);
            e.number(v(2));
            e.text(br#","cause":"#);
            e.opt(v(6));
            e.text(br#","delta":"#);
            let delta = v(3) as i32;
            if delta < 0 {
                e.byte(b'-')
            }
            e.number(delta.unsigned_abs());
            e.text(br#","kind":"SHOCK"}"#)
        }
        1 => {
            e.text(br#"{"amount":"#);
            e.number(v(4));
            e.text(br#","cause":"#);
            e.opt(v(6));
            e.text(br#","creditor":"#);
            e.number(v(3));
            e.text(br#","debtor":"#);
            e.number(v(2));
            e.text(br#","kind":"CONTRACT"}"#)
        }
        _ => e.intention(q, i, lines),
    }
    e.0
}

impl Encoder {
    #[inline(never)]
    fn size(&mut self, name: &[u8], l: List, i: u32) {
        self.text(name);
        self.amount(super::ledger::wide(l.at(i, 5), l.at(i, 6)))
    }
    fn loan(&mut self, l: List, i: u32) {
        let v = |k| l.at(i, k);
        self.size(br#"{"amount":"#, l, i);
        self.field(br#","creditor":"#, v(2));
        self.field(br#","debtor":"#, v(3));
        self.field(br#","dueDate":{"day":"#, v(10));
        self.field(br#","month":"#, v(9));
        self.text(br#","year":"#);
        if (v(8) as i32) < 0 {
            self.byte(b'-')
        }
        self.number((v(8) as i32).unsigned_abs());
        self.field(br#"},"fact":"#, v(7));
        self.field(br#","kind":"LOAN","resource":"#, v(4))
    }
}
#[inline(never)]
pub(super) fn posting(l: List, i: u32) -> u64 {
    let v = |k| l.at(i, k);
    let mut e = Encoder(0xcbf29ce484222325);
    match v(1) {
        0 | 1 => {
            e.field(br#"{"account":"#, v(2));
            e.size(br#","amount":"#, l, i);
            if v(1) == 0 {
                e.text(br#","kind":"PRODUCTION""#)
            } else {
                e.text(br#","kind":"LOSS""#)
            }
            e.field(br#","resource":"#, v(4))
        }
        2 => {
            e.size(br#"{"amount":"#, l, i);
            e.field(br#","from":"#, v(2));
            e.field(br#","kind":"TRANSFER","resource":"#, v(4));
            e.field(br#","to":"#, v(3))
        }
        3 => {
            e.field(br#"{"account":"#, v(2));
            e.size(br#","kind":"RESERVE","quantity":"#, l, i);
            e.field(br#","resource":"#, v(4))
        }
        4 => {
            e.size(br#"{"kind":"RELEASE","quantity":"#, l, i);
            e.field(br#","reservation":"#, v(2))
        }
        5 => e.loan(l, i),
        _ => {
            e.size(br#"{"amount":"#, l, i);
            e.field(br#","kind":"PAYMENT","obligation":"#, v(2))
        }
    }
    e.byte(b'}');
    e.0
}
