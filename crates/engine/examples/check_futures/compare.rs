//! Diagnostic assertions over immutable records, including off-screen residents.
use super::*;

pub(super) fn observe(v: &Census, s: &social::Social) {
    let buyer = v.day(7, 15).unwrap();
    let shop = v.day(9, 15).unwrap();
    let boss = v.day(8, 15).unwrap();
    assert_eq!(buyer.accounts(), [s.cash, s.debt, 0]);
    assert_eq!(shop.accounts(), [s.creditor, 0, s.debt]);
    assert_eq!(boss.accounts(), [s.payroll, 0, 0]);
    assert_eq!(s.cash + s.creditor + s.payroll, 20);
    assert_eq!(
        buyer.negotiation(),
        (s.refused, s.quote, s.tone, s.listeners)
    );
    assert_eq!(buyer.negotiation(), shop.negotiation());
    assert_eq!(buyer.memory(), (false, 0));
    assert_eq!(
        shop.memory(),
        (v.market().unwrap().choice.report(), s.judgment)
    );
    assert_eq!(boss.memory(), (false, 0));
    assert_eq!(boss.negotiation(), (false, 0, 0, 0));
    assert_eq!(v.day(7, 3).unwrap().hunger().points, 3600);
    assert_eq!(v.day(7, 4).unwrap().hunger().points, 4800);
    assert_eq!(v.day(7, 3).unwrap().hunger().remainder, 17);
    assert_eq!(v.day(7, 16), None);
    assert_eq!(v.day(7, 15), Some(buyer));
}

fn finances(a: &Path, b: &Path) {
    let (x, y) = (&a.social, &b.social);
    same(&x.day3, &y.day3);
    same(&x.prefix, &y.prefix);
    assert_ne!(x.archive, y.archive);
    assert_eq!((x.wage, x.debt, x.judgment, x.refused), (0, 5, -3200, true));
    assert_eq!(
        (y.wage, y.debt, y.judgment, y.refused),
        (5, 0, -1000, false)
    );
    assert_eq!((x.quote, x.tone, x.listeners), (5, 1, 2));
    assert_eq!((y.quote, y.tone, y.listeners), (5, 1, 2));
    assert_eq!(a.month.day(7, 5).unwrap().accounts(), [5, 5, 0]);
    assert_eq!(b.month.day(7, 5).unwrap().accounts(), [10, 5, 0]);
    assert_eq!(b.month.day(7, 6).unwrap().accounts(), [5, 0, 0]);
    assert_eq!(a.month.day(7, 15).unwrap().anger(), 2100);
    assert_eq!(b.month.day(7, 15).unwrap().anger(), 0);
    assert_eq!(a.month.day(9, 6).unwrap().anger(), 1200);
    assert_eq!(a.month.day(9, 30).unwrap().anger(), 0);
}

pub(super) fn branches(a: &Path, b: &Path, w: u32) {
    finances(a, b);
    let first =
        (1..=30).find(|&day| (0..100).any(|id| a.month.day(id, day) != b.month.day(id, day)));
    assert_eq!(first, Some(5));
    for day in 1..=30 {
        for id in (0..7).chain(10..100) {
            assert_eq!(a.month.day(id, day), b.month.day(id, day));
        }
    }
    assert_eq!(
        a.visit.market().unwrap().choice.draw(),
        b.visit.market().unwrap().choice.draw()
    );
    assert!(!a.month.day(7, 5).unwrap().employed());
    assert!(b.month.day(7, 5).unwrap().employed());
    println!("history width={w} day3=equal before=432099 first=432100 salary=0/5 debt=5/0");
    println!(
        "request width={w} quote=5/5 assessment=-3200/-1000 answer=Refuse/Ask tone=1/1 listeners=2/2"
    );
    println!(
        "continue width={w} direct=split+permuted+reopened day=30 private=equal others_daily=97"
    );
}

pub(super) fn foreign(t: &Trial<'_>, root: &Census, b: &Path) {
    use hermeneutic_core::{Refusal, society::SocietyError};
    let mut m = b.visit.market().unwrap();
    m.balances = [20, 0, 0];
    let stale = root
        .bind(m)
        .unwrap()
        .advance(t.gpu, 15, Order::Forward, t.width);
    assert_eq!(stale, Err(SocietyError::Refused(Refusal::Conflict)));
    let mut broken = b.visit.save();
    broken[135] ^= 1;
    assert!(Census::reopen(t.gpu, &broken, t.width).is_err());
    assert_eq!(root.market(), None);
}
