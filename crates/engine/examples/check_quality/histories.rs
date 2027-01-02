//! Three histories with a common formation, identical work and distinct causes.
use super::*;

fn training(regular: &Guild, low: &Guild) {
    let (teacher, normal) = regular.training().unwrap();
    let (other, limited) = low.training().unwrap();
    assert_eq!(teacher, other);
    for ((actor, a), (student, b)) in normal.into_iter().zip(limited) {
        assert_eq!(actor, student);
        assert_eq!((a.before, a.end), (b.before, b.end));
        assert!(a.correct && b.correct && a.after > b.after);
    }
}

fn same_contract(first: &Cut, control: &Cut) {
    let a = first.work();
    let b = control.work();
    assert!(first.day == control.day);
    assert!(first.choice() == control.choice());
    assert_eq!(a.expected, b.expected);
    let (left, right) = (&a.delivery, &b.delivery);
    assert_eq!(
        (left.customer, left.provider),
        (right.customer, right.provider)
    );
    assert_eq!((left.start, left.price), (right.start, right.price));
    assert!(a.produced > b.produced && a.observed > b.observed);
    assert!(a.durability > b.durability);
}

fn controls(first: &Cut, low: &Cut, material: &Cut) {
    same_contract(first, low);
    same_contract(first, material);
    let a = first.work();
    let b = low.work();
    let c = material.work();
    assert_eq!(a.material, b.material);
    assert!(a.delivery.precision > b.delivery.precision);
    assert_eq!(a.delivery.precision, c.delivery.precision);
    assert!(a.material > c.material);
}

fn failures<'a>(cut: &'a Cut, first: &Work) -> impl Iterator<Item = &'a Failure> {
    let original = first.delivery;
    cut.report()
        .failures
        .iter()
        .filter(move |f| (f.day, f.index) == (original.day, original.index))
}

pub(super) fn rework(first: &Cut, next: &Cut, last: &Cut, branch: &str, data: &mut Indicators) {
    let a = first.work();
    let b = last.work();
    let source = a.delivery;
    let fault = b.rework.as_ref().unwrap();
    let mut linked = failures(next, a).chain(failures(last, a));
    assert!(linked.any(|reported| reported == fault));
    assert_eq!((fault.day, fault.index), (source.day, source.index));
    assert_eq!(
        (fault.customer, fault.provider),
        (source.customer, source.provider)
    );
    assert_eq!(fault.durability, a.durability);
    assert!(fault.usage >= fault.durability && fault.usage > 0);
    assert!(last.day.start > next.day.start && next.day.start > first.day.start);
    assert_eq!(b.delivery.customer, source.customer);
    assert!(b.delivery.price > 0 && b.delivery.end - b.delivery.start == 300);
    assert!(source.end < b.delivery.start);
    let found = if failures(next, a).next().is_some() {
        next.day.start
    } else {
        last.day.start
    };
    record(first, b, found, branch, data);
}

fn record(first: &Cut, b: &Work, found: u32, branch: &str, data: &mut Indicators) {
    let a = first.work();
    let source = a.delivery;
    let fault = b.rework.as_ref().unwrap();
    let training = first.guild.inspections()[0].conditions.training;
    data.add(
        "service",
        branch,
        &[
            training.into(),
            a.material.into(),
            source.precision.into(),
            a.expected.into(),
            a.produced.into(),
            a.observed.into(),
            a.durability.into(),
            fault.usage.into(),
            (found / 86400 + 1).into(),
            source.price.into(),
            b.delivery.price.into(),
            (b.delivery.end - b.delivery.start).into(),
        ],
    );
}

impl Trial<'_> {
    fn school(&self, reservation: Counter, training: u32) -> Guild {
        let (guild, day, round) = reservation
            .close_quality(
                self.gpu,
                Response::Arrived,
                Conditions {
                    training,
                    ..Conditions::default()
                },
                self.width,
            )
            .unwrap();
        day.audit().unwrap();
        assert!(round.deliveries.is_empty());
        assert!(guild.before_training().unwrap().schedule().station() == day.after);
        let station = guild.market().schedule().station();
        assert_eq!(station.inputs + 2, day.after.inputs);
        assert_eq!(station.revision, day.after.revision + 2);
        guild
    }

    fn follow(&self, first: &Cut, branch: &str, data: &mut Indicators) {
        let next = self.day(&first.guild);
        let last = self.day(&next.guild);
        rework(first, &next, &last, branch, data);
    }

    pub(super) fn histories(&self, data: &mut Indicators) -> Cut {
        let village = Guild::open(map::open(self.gpu, self.width)).unwrap();
        let common = self.reserve(&village);
        let trained = self.school(common.clone(), 8000);
        let less = self.school(common, 2000);
        training(&trained, &less);
        let orders = self.reserve(&trained);
        let first = self.settle(orders.clone(), Conditions::default());
        let material = self.settle(
            orders,
            Conditions {
                material: 2000,
                ..Conditions::default()
            },
        );
        let low = self.day(&less);
        controls(&first, &low, &material);
        self.follow(&material, "material", data);
        self.follow(&low, "training", data);
        first
    }
}
