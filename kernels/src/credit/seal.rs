//! Reproduce the exact historical FNV receipt over sorted JSON fields,
//! including the prior revision in both assent checks.
use super::{Action, Item, Terms, offer::Party};
use crate::rules::Encoder;
const START: u64 = 0xcbf29ce484222325;
impl Encoder {
    fn party(&mut self, p: Party) {
        self.field(br#"{"account":"#, p.account);
        self.field(br#","resident":"#, p.person);
        self.byte(b'}')
    }
    fn pledge(&mut self, t: &Terms) {
        if t.quantity == 0 {
            return self.text(b"null");
        }
        self.field(br#"{"quantity":"#, t.quantity);
        self.field(br#","release":"#, t.release);
        self.field(br#","reserve":"#, t.reserve);
        self.field(br#","resource":"#, t.resource);
        self.byte(b'}')
    }
    fn prior(&mut self, r: Item) {
        self.field(br#"{"amount":"#, r.amount);
        self.field(br#","charge":"#, r.charge);
        self.field(br#","chargeBalance":"#, r.fees);
        self.field(br#","charged":"#, r.charged);
        self.field(br#","due":"#, r.due);
        self.field(br#","forgiven":"#, r.forgiven);
        self.field(br#","id":"#, r.id);
        self.field(br#","outstanding":"#, r.left);
        self.field(br#","paid":"#, r.paid);
        self.field(br#","revision":"#, r.revision);
        self.byte(b'}')
    }
    fn change(&mut self, p: Action) {
        self.field(br#"{"actor":"#, p.actor);
        self.field(br#","at":"#, p.at);
        if p.kind == 6 {
            self.field(br#","change":{"due":"#, p.value);
            self.text(br#","kind":"EXTEND"}"#)
        } else {
            self.field(br#","change":{"amount":"#, p.value);
            self.text(br#","kind":"FORGIVE"}"#)
        }
        self.field(br#","id":"#, p.id);
        self.field(br#","installment":"#, p.target);
        self.field(br#","kind":"PROPOSE","revision":"#, p.revision);
        self.byte(b'}')
    }
}
pub(super) fn contract(t: &Terms) -> u64 {
    let mut e = Encoder(START);
    e.field(br#"{"at":"#, t.at);
    e.text(br#","creditor":"#);
    e.party(t.lender);
    e.field(br#","currency":"#, t.currency);
    e.text(br#","debtor":"#);
    e.party(t.borrower);
    e.field(br#","due":"#, t.due);
    e.field(br#","fact":"#, t.fact);
    e.text(br#","formatVersion":1,"guarantee":"#);
    e.pledge(t);
    e.text(br#","installments":["#);
    for (i, r) in t.rows().iter().enumerate() {
        if i > 0 {
            e.byte(b',')
        }
        e.field(br#"{"amount":"#, r.amount);
        e.field(br#","charge":"#, r.charge);
        e.field(br#","due":"#, r.due);
        e.field(br#","id":"#, r.id);
        e.byte(b'}')
    }
    e.field(br#"],"meeting":"#, t.meeting);
    e.field(br#","principal":"#, t.principal);
    e.byte(b'}');
    e.0
}
pub(super) fn amendment(hash: u64, p: Action, r: Item) -> u64 {
    let mut e = Encoder(START);
    e.text(br#"{"contract":""#);
    for j in (0..16).rev() {
        let nibble = (hash >> (4 * j)) as usize & 15;
        e.byte(b"0123456789abcdef"[nibble])
    }
    e.text(br#"","prior":"#);
    e.prior(r);
    e.text(br#","proposal":"#);
    e.change(p);
    e.byte(b'}');
    e.0
}
