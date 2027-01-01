//! Real conversations, private receipt chains and revisions of loan offers.
use hermeneutic_core::{
    LocalGpu, Refusal,
    loans::Address,
    rumors::{Observation, Reception, Report, Rumors, Style, Version},
    scene::Act,
    society::{Program, SocietyError},
};
#[path = "check_rumors/setup.rs"]
mod setup;
use setup::*;

struct Run<'a>(&'a LocalGpu, u32);

impl Run<'_> {
    fn ring(&self) {
        let mut a = self.witness(A, Version::Missed);
        let mut b = self.person(B);
        let mut c = self.person(C);
        let ab = self.say(&a, 110, Style::Quote);
        assert_eq!(self.hear(&mut b, &ab, LISTEN), 1);
        let first = b.copy(1).unwrap();
        assert_eq!((first.fidelity, first.weight), (8000, 6400));
        let bc = self.say(&b, 120, Style::Quote);
        assert_eq!(self.hear(&mut c, &bc, LISTEN), 1);
        let second = c.copy(1).unwrap();
        assert_eq!((second.speaker, second.source), (Some(B), Some(A)));
        assert_eq!((second.fidelity, second.weight), (6400, 5120));
        let ca = self.say(&c, 130, Style::Quote);
        assert_eq!(self.hear(&mut a, &ca, LISTEN), 2);
        let link = a.trace(2).unwrap();
        assert_eq!(link.root, (A, 50));
        assert_eq!(link.previous, Some((C, 1)));
        assert_eq!(link.occurrence, Some(40));
        assert_eq!(a.state().weights, [0, 10000, 0]);
        assert_eq!(a.state().origins, 1);
        assert_eq!(a.state().decision.unwrap().receipt, 1);
        println!(
            "ring width={} first=6400 second=5120 origins=1 own=10000",
            self.1
        );
    }
    fn withdrawal(&self) {
        let a = self.witness(A, Version::Missed);
        let d = self.witness(D, Version::Missed);
        let mut b = self.person(B);
        let first = self.say(&a, 110, Style::Quote);
        let second = self.say(&d, 120, Style::Quote);
        let stop = self.say(&a, 130, Style::Retract);
        self.hear(&mut b, &first, LISTEN);
        self.hear(&mut b, &second, LISTEN);
        assert_eq!(b.state().weights, [0, 12800, 0]);
        assert_eq!(b.state().origins, 2);
        let before = b.save();
        let wrong = Reception {
            trust: 6000,
            target: Some(2),
        };
        assert_eq!(
            b.hear(self.0, &stop, wrong, self.1),
            Err(SocietyError::Refused(Refusal::Conflict))
        );
        assert_eq!(b.save(), before);
        assert_eq!(self.hear(&mut b, &stop, EDIT), 3);
        assert_eq!(b.copy(3).unwrap().version, None);
        assert_eq!(b.state().weights, [0, 6400, 0]);
        assert_eq!(b.state().origins, 1);
        assert_eq!(b.state().accepted, Some(Version::Missed));
        assert_eq!(b.state().decision.unwrap().receipt, 1);
        let kept = b.save();
        assert_eq!(
            b.hear(self.0, &stop, EDIT, self.1),
            Err(SocietyError::Refused(Refusal::Duplicate))
        );
        assert_eq!(b.save(), kept);
        println!(
            "withdraw width={} combined=12800 remaining=6400 sources=1",
            self.1
        );
    }
    fn privacy(&self) {
        let a = self.witness(A, Version::Explained);
        let mut b = self.person(B);
        let mut c = self.person(C);
        let book = self.book();
        let cash = book.save();
        let partial = self.say(&a, 110, Style::Omit);
        self.hear(&mut b, &partial, LISTEN);
        self.hear(&mut c, &partial, LISTEN);
        let old = b.state();
        assert_eq!(old.accepted, Some(Version::Missed));
        assert_eq!(old.judgment.revised.answer, Act::Refuse);
        let mut restored = Rumors::reopen(self.0, &b.save(), self.1).unwrap();
        let turn = self.turn(A, 200, true);
        let correction =
            Report::speak(self.0, &turn, a.memory(1).unwrap(), Style::Correct, self.1).unwrap();
        let away = c.save();
        assert_eq!(
            c.hear(self.0, &correction, EDIT, self.1),
            Err(SocietyError::Refused(Refusal::Denied))
        );
        assert_eq!(c.save(), away);
        assert_eq!(c.state().judgment.revised.answer, Act::Refuse);
        assert_eq!(self.hear(&mut b, &correction, EDIT), 2);
        self.hear(&mut restored, &correction, EDIT);
        assert_eq!(restored.save(), b.save());
        assert_eq!(restored.state(), b.state());
        self.cuts(&b, old);
        assert_eq!(book.save(), cash);
        assert_eq!(book.balance(B).unwrap().account.cash, 10);
        self.masks(&a, &b);
        println!(
            "change width={} before=-3200 after=-2300 away=-3200 cash=10",
            self.1
        );
    }
    fn cuts(&self, b: &Rumors, old: hermeneutic_core::rumors::Reading) {
        assert_eq!(b.at(self.0, 109, self.1).unwrap().accepted, None);
        assert_eq!(b.at(self.0, 199, self.1).unwrap(), old);
        let new = b.at(self.0, 200, self.1).unwrap();
        assert_eq!(new, b.state());
        assert_eq!(new.accepted, Some(Version::Explained));
        assert_eq!(new.weights, [0, 0, 6400]);
        assert_eq!(new.judgment.revised.total, -2300);
        assert_eq!(old.judgment.revised.total, -3200);
        let effect = new.decision.unwrap();
        assert_eq!((effect.before, effect.after), (Act::Refuse, Act::Accept));
        assert_eq!((effect.delta, effect.receipt), (900, 2));
        assert_eq!(b.copy(2).unwrap().target, Some(1));
    }
    fn masks(&self, a: &Rumors, b: &Rumors) {
        for style in [Style::Mistake, Style::Lie] {
            let mut other = self.person(B);
            let distorted = self.say(a, 110, style);
            self.hear(&mut other, &distorted, LISTEN);
            assert_eq!(other.copy(1), b.copy(1));
            assert_eq!(other.trace(1).unwrap().style, Some(style));
        }
    }
    fn dispute(&self) {
        let mut a = self.witness(A, Version::Missed);
        let d = self.witness(D, Version::Kept);
        let mut b = self.person(B);
        self.hear(&mut b, &self.say(&a, 110, Style::Quote), LISTEN);
        let opposite = self.say(&d, 120, Style::Quote);
        self.hear(&mut b, &opposite, LISTEN);
        self.hear(&mut a, &opposite, LISTEN);
        assert_eq!(a.copy(2).unwrap().version, Some(Version::Kept));
        assert_eq!(a.state().accepted, Some(Version::Missed));
        assert_eq!(a.state().weights, [0, 10000, 0]);
        assert_eq!(b.state().accepted, None);
        assert_eq!(b.state().weights, [6400, 6400, 0]);
        assert_eq!(b.state().decision.unwrap().delta, 1200);
        let mut c = self.person(C);
        self.hear(&mut c, &self.say(&a, 130, Style::Anonymous), LISTEN);
        self.hear(&mut c, &self.say(&a, 140, Style::Anonymous), LISTEN);
        assert_eq!(c.copy(2).unwrap().source, None);
        assert_eq!(c.state().origins, 1);
        assert_eq!(c.state().weights, [0, 6400, 0]);
        self.hear(&mut c, &self.say(&a, 150, Style::Quote), LISTEN);
        assert_eq!(c.state().weights, [0, 6400, 0]);
        assert_eq!(c.state().decision.unwrap().receipt, 1);
    }
    fn limits(&self) {
        let a = self.witness(A, Version::Missed);
        let prior = a.memory(1).unwrap();
        let other = self.turn(B, 110, false);
        assert_eq!(
            Report::speak(self.0, &other, prior, Style::Quote, self.1).err(),
            Some(SocietyError::Refused(Refusal::Denied))
        );
        let late = self.turn(A, 1_000_000, false);
        assert_eq!(
            Report::speak(self.0, &late, prior, Style::Quote, self.1).err(),
            Some(SocietyError::Refused(Refusal::Time))
        );
        let mut b = self.person(B);
        let stale = self.say(&a, 110, Style::Retract);
        assert_eq!(
            b.hear(self.0, &stale, EDIT, self.1),
            Err(SocietyError::Refused(Refusal::Missing))
        );
        let tampered = Reception {
            trust: 10001,
            target: None,
        };
        let news = self.say(&a, 120, Style::Quote);
        assert_eq!(
            b.hear(self.0, &news, tampered, self.1),
            Err(SocietyError::Refused(Refusal::Range))
        );
        assert_eq!(b.state().accepted, None);
        self.crossed(b, &news);
    }
    fn crossed(&self, mut b: Rumors, news: &Report) {
        let wrong = Address {
            evaluated: D,
            ..b.address()
        };
        let mut other = Rumors::open(self.0, wrong, B, -2000, self.1).unwrap();
        assert_eq!(
            other.hear(self.0, news, LISTEN, self.1),
            Err(SocietyError::Refused(Refusal::Denied))
        );
        self.hear(&mut b, news, LISTEN);
        let attempt = self.turn(B, 140, false);
        assert_eq!(
            Report::speak(
                self.0,
                &attempt,
                b.memory(1).unwrap(),
                Style::Retract,
                self.1
            )
            .err(),
            Some(SocietyError::Refused(Refusal::Denied))
        );
        assert_eq!(
            self.0.resolve(Program::Rumors, &[0; 8 + 17 * 24], self.1),
            Err(SocietyError::Refused(Refusal::Capacity))
        );
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let run = Run(&gpu, width);
        run.ring();
        run.withdrawal();
        run.privacy();
        run.dispute();
        run.limits();
    }
}
