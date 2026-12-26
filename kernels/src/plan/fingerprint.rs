//! Stream the old canonical state, including already-paid experience
//! and any earlier failure. There is no per-lane string allocation.
use super::*;
use crate::rules::Encoder;
fn maybe(e: &mut Encoder, v: u32) {
    if v == NONE {
        e.text(b"null")
    } else {
        e.number(v)
    }
}
fn signed(e: &mut Encoder, v: u32) {
    let s = v as i32;
    if s < 0 {
        e.byte(b'-')
    }
    e.number(s.unsigned_abs())
}
fn comma(e: &mut Encoder, i: usize) {
    if i != 0 {
        e.byte(b',')
    }
}
#[inline(never)]
fn gate(e: &mut Encoder, l: List, i: u32) {
    if l.at(i, 3) == 0 {
        return e.text(b"null");
    }
    e.text(br#"{"loss":"#);
    signed(e, l.at(i, 6));
    e.text(br#","path":["#);
    let mut path = l.at(i, 5);
    while path != 0 {
        e.number((path & 1023) - 1);
        path >>= 10;
        if path != 0 {
            e.byte(b',')
        }
    }
    e.field(br#"],"proposition":"#, l.at(i, 3));
    e.field(br#","version":"#, l.at(i, 4));
    e.byte(b'}')
}
#[inline(never)]
fn step(e: &mut Encoder, l: List, i: u32) {
    let v = |k| l.at(i, k);
    e.field(br#"{"cause":"#, v(12));
    e.text(br#","gain":"#);
    signed(e, v(2));
    e.text(br#","gate":"#);
    gate(e, l, i);
    e.field(br#","goal":"#, v(13));
    e.text(br#","grants":"#);
    maybe(e, v(15));
    e.field(br#","id":"#, v(0));
    e.field(br#","learnedAt":"#, v(11));
    e.field(br#","owner":"#, v(10));
    e.text(br#","payee":"#);
    maybe(e, v(8));
    e.field(br#","price":"#, v(7));
    e.text(br#","requires":"#);
    maybe(e, v(14));
    e.field(br#","seconds":"#, v(1));
    e.text(br#","tool":"#);
    maybe(e, v(9));
    e.byte(b'}')
}
#[inline(never)]
fn abandoned(e: &mut Encoder, data: Option<[u32; 8]>) {
    let Some(row) = data else {
        return e.text(b"null");
    };
    let reasons: [&[u8]; 9] = [
        b"RESOURCE",
        b"TIME",
        b"TERMS",
        b"PREREQUISITE",
        b"DENIED",
        b"CLOSED",
        b"BUSY",
        b"NEWS",
        b"QUIT",
    ];
    e.field(br#"{"at":"#, row[0]);
    e.field(br#","cause":"#, row[4]);
    e.field(br#","goal":"#, row[1]);
    e.text(br#","observed":"#);
    maybe(e, row[6]);
    e.field(br#","paid":"#, row[7]);
    e.text(br#","reason":""#);
    e.text(reasons[row[5] as usize]);
    e.field(br#"","root":"#, row[2]);
    e.field(br#","step":"#, row[3]);
    e.byte(b'}')
}
#[inline(never)]
fn ledger(e: &mut Encoder, r: &Run) {
    e.text(br#","completed":["#);
    for (i, row) in r.success[..r.n as usize].iter().enumerate() {
        comma(e, i);
        e.field(br#"{"at":"#, row[0]);
        e.field(br#","from":"#, row[1]);
        e.text(br#","operation":"#);
        maybe(e, row[4]);
        e.field(br#","price":"#, row[3]);
        e.field(br#","step":"#, row[2]);
        e.byte(b'}')
    }
    e.text(br#"],"formatVersion":1,"holds":["#);
    for (i, h) in r.holds[..r.held].iter().enumerate() {
        comma(e, i);
        e.field(br#"{"account":"#, h[1]);
        e.field(br#","id":"#, h[0]);
        e.field(br#","operationId":"#, h[4]);
        e.field(br#","quantity":"#, h[3]);
        e.field(br#","resource":"#, h[2]);
        e.byte(b'}')
    }
    e.text(br#"],"lastAbandoned":"#);
    abandoned(e, r.prior)
}
#[inline(never)]
pub(super) fn digest(r: &Run) -> [u32; 2] {
    let mut e = Encoder(0xcbf29ce484222325);
    e.field(br#"{"at":"#, r.at);
    ledger(&mut e, r);
    e.field(br#","paid":"#, r.paid);
    e.field(br#","route":{"account":"#, r.who.account);
    e.field(br#","at":"#, r.who.at);
    e.field(br#","currency":"#, r.who.coin);
    e.field(br#","deadline":"#, r.deadline);
    e.field(br#","goal":"#, r.goal);
    e.field(br#","resident":"#, r.who.id);
    e.text(br#","steps":["#);
    for i in 0..r.steps.n {
        comma(&mut e, i as usize);
        step(&mut e, r.steps, i)
    }
    e.text(br#"]},"status":""#);
    e.text(match r.status {
        0 => b"ACTIVE",
        1 => b"COMPLETED",
        _ => b"ABANDONED",
    });
    e.text(br#""}"#);
    [e.0 as u32, (e.0 >> 32) as u32]
}
