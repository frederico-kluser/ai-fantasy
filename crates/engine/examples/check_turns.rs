//! FUT-10. Competing initiatives, direct and partial hearing and a suspended reply.
use hermeneutic_core::{
    LocalGpu, Refusal,
    appraisal::{Mind, Reaction, Reading},
    listeners::{Acoustics, Presence},
    resident::{Perception, Signal},
    scene::{Act, Tone, Topic, Volume, dialogue::Hearing},
    society::SocietyError,
    turns::{Conversation, Intention, Proposal, Reason, SceneV1, TurnRecord, Will},
    world_map::{Scenario, WorldMap},
};
const CAST: [u32; 3] = [17, 0, 99];
const START: SceneV1 = SceneV1 {
    id: 12,
    origin: 400,
    step: 2,
    tick: 24,
    fact: 76,
    seed: 0xfabc_1257_0000_0001,
};
const CREDIT: Proposal = Proposal {
    account: 31,
    good: 3,
    quantity: 1,
    amount: 90,
    due: 1200,
};

fn cast() -> [Will<'static>; 3] {
    CAST.map(Will::idle)
}

fn people(distance: u32) -> [Presence; 3] {
    let present = |person, position| Presence {
        person,
        place: 42,
        position,
        attentive: true,
    };
    [present(17, 7), present(0, 8), present(99, 7 + distance)]
}

fn scene(people: &[Presence]) -> Acoustics<'_> {
    let scenario = Scenario {
        population: 100,
        crisis: false,
    };
    Acoustics {
        map: WorldMap::import(&[42], &[], &[], scenario).unwrap(),
        people,
        barriers: &[],
        noise: 0,
    }
}

fn request() -> [Will<'static>; 3] {
    let mut wills = cast();
    wills[0].urgency = 7200;
    wills[0].intent = Intention::Request {
        creditor: 0,
        proposal: CREDIT,
    };
    wills
}

struct Probe<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}
impl Probe<'_> {
    fn open(&self) -> Conversation {
        Conversation::open(self.gpu, START, &CAST, self.width).unwrap()
    }
    fn step(&self, dialogue: &mut Conversation, wills: &[Will<'_>], distance: u32) -> TurnRecord {
        dialogue
            .advance(self.gpu, scene(&people(distance)), wills, self.width)
            .unwrap()
    }

    fn offense(&self) -> Reaction {
        let receipt = Perception {
            id: 1,
            recipient: 17,
            source: None,
            subject: 9,
            signal: Signal::Offense,
            importance: 6000,
            fidelity: 10000,
            at: 448,
        };
        let reading = Reading {
            receipt,
            act: Act::Refuse,
            impact: -6000,
            own: 0,
            external: 0,
            exposure: 0,
            novelty: 0,
            confidence: 10000,
            risk: 0,
            direct: true,
            exercise: 0,
            practice: 0,
        };
        let reaction = Mind::new(17, [0; 10])
            .advance(self.gpu, 448, &[reading], self.width)
            .unwrap();
        assert_eq!(reaction.tone, 600);
        reaction
    }

    fn ask(&self) -> TurnRecord {
        let reaction = self.offense();
        let mut wills = CAST.map(Will::idle);
        wills[0].intent = Intention::Ask {
            listener: Some(0),
            about: 99,
        };
        wills[0].urgency = 7500;
        wills[0].reaction = Some(&reaction);
        wills[2].intent = Intention::Tell {
            listener: None,
            about: 17,
        };
        wills[2].urgency = 7499;
        let mut branch = self.open();
        let prior = branch.save();
        wills[1].reaction = Some(&reaction);
        assert_eq!(
            branch.advance(self.gpu, scene(&people(2)), &wills, self.width),
            Err(SocietyError::Refused(Refusal::Conflict))
        );
        assert_eq!(branch.save(), prior);
        wills[1].reaction = None;
        self.step(&mut branch, &wills, 2)
    }

    fn question(&self) {
        let turn = self.ask();
        assert_eq!(turn.reason(99), Some(Reason::Outbid));
        assert_eq!(turn.person(2), Some(99));
        assert_eq!((turn.id, turn.at), (12u64 << 32 | 76, 448));
        let speech = turn.speech.unwrap();
        assert_eq!(
            (speech.author, speech.targets, speech.topic),
            (0, Some(2), Topic::Person(2))
        );
        assert_eq!(
            (speech.act, speech.tone, speech.intensity, speech.volume),
            (Act::Ask, Tone::Aggressive, 7500, Volume::Normal)
        );
        assert_eq!((turn.speaker, turn.target), (Some(17), Some(0)));
        assert_eq!(turn.witness(0).unwrap().mentioned, Some(99));
        assert_eq!(turn.witness(99).unwrap().mentioned, Some(99));
        println!(
            "question width={} speaker=17 target=0 mentioned=99 fact=76 at=448 tone=Aggressive outbid=99",
            self.width
        );
    }

    fn distance(&self) {
        let mut wills = request();
        wills[2].trust = -4000;
        let direct = self.step(&mut self.open(), &wills, 8);
        let partial = self.step(&mut self.open(), &wills, 9);
        let far = self.step(&mut self.open(), &wills, 17);
        assert_eq!(direct.speech, partial.speech);
        assert_eq!(direct.speech, far.speech);
        let intended = direct.witness(0).unwrap();
        assert_eq!(intended.terms.unwrap().amount, 90);
        let nearby = direct.witness(99).unwrap();
        assert_eq!(nearby.act, Some(Act::Request));
        assert_eq!(nearby.terms, None);
        assert_eq!(
            nearby.hearing,
            Hearing::Direct {
                tick: 24,
                fact: 76,
                tone: Some(Tone::Aggressive)
            }
        );
        let fragment = partial.witness(99).unwrap();
        assert_eq!(fragment.hearing, Hearing::Fragment { tick: 24, fact: 76 });
        assert_eq!(
            (fragment.act, fragment.terms, fragment.speaker),
            (None, None, None)
        );
        assert_eq!(partial.draw(99).unwrap().word, 1_933_661_086);
        let absent = far.witness(99).unwrap();
        assert_eq!(absent.hearing, Hearing::Absent);
        assert_eq!(
            (absent.act, absent.terms, absent.speaker),
            (None, None, None)
        );
        println!(
            "distance width={} near=direct middle=fragment far=absent private=90 draw=1933661086",
            self.width
        );
    }

    fn unheard(&self) {
        let mut wills = request();
        wills[1].listening = false;
        let mut ignored = self.open();
        let first = self.step(&mut ignored, &wills, 2);
        assert_eq!(first.witness(0).unwrap().hearing, Hearing::Absent);
        assert_eq!(ignored.awaiting(), None);
        assert_eq!(self.step(&mut ignored, &cast(), 2).act, Act::StaySilent);
        let mut remote = self.open();
        let mut positions = people(2);
        positions[1].position = 40;
        let far = remote
            .advance(self.gpu, scene(&positions), &request(), self.width)
            .unwrap();
        assert_eq!(far.witness(0).unwrap().terms, None);
        assert_eq!(remote.awaiting(), None);
    }

    fn complete(&self, session: &mut Conversation) -> [TurnRecord; 2] {
        let mut seller = cast();
        seller[1].resources = 70;
        let offer = self.step(session, &seller, 2);
        assert_eq!(offer.act, Act::Offer);
        assert_eq!(offer.in_reply_to, Some((12u64 << 32) | 76));
        let terms = offer.terms.unwrap();
        assert_eq!((terms.amount, terms.version), (70, 2));
        assert_eq!((terms.debtor, terms.creditor, terms.account), (17, 0, 31));
        assert_eq!(session.awaiting(), Some(17));
        let mut buyer = cast();
        buyer[0].resources = 100;
        let acceptance = self.step(session, &buyer, 2);
        assert_eq!(acceptance.act, Act::Accept);
        let agreement = acceptance.agreement().unwrap();
        assert_eq!(agreement.terms(), terms);
        assert_eq!(agreement.origin(), (12u64 << 32) | 76);
        assert_eq!(agreement.proposal(), offer.id);
        assert_eq!(agreement.acceptance(), acceptance.id);
        assert_eq!(agreement.at(), 458);
        assert_eq!(acceptance.in_reply_to, Some(offer.id));
        assert_eq!(acceptance.resumed(17), Some(true));
        assert_eq!(session.awaiting(), None);
        [offer, acceptance]
    }

    fn interrupt(&self) {
        let mut branch = self.open();
        let request = self.step(&mut branch, &request(), 2);
        assert_eq!(request.act, Act::Request);
        assert_eq!(request.terms.unwrap().version, 1);
        assert_eq!(request.witness(99).unwrap().act, Some(Act::Request));
        assert_eq!(request.resumed(0), Some(false));
        assert_eq!(branch.awaiting(), Some(0));
        assert_eq!(branch.next_second(), 452);
        let mut wills = cast();
        wills[2].intent = Intention::Tell {
            listener: None,
            about: 17,
        };
        wills[2].urgency = 9000;
        let interjection = self.step(&mut branch, &wills, 2);
        assert_eq!(interjection.speech.unwrap().targets, None);
        assert!(interjection.interrupted);
        assert_eq!(interjection.reason(0), Some(Reason::Outbid));
        assert_eq!(branch.awaiting(), Some(0));
        assert_eq!(branch.next_second(), 454);
        let bytes = branch.save();
        let mut reopened = Conversation::restore(self.gpu, &bytes, self.width).unwrap();
        assert_eq!(reopened, branch);
        assert_eq!(self.complete(&mut branch), self.complete(&mut reopened));
        assert_eq!(branch.save(), reopened.save());
        let mut bad = bytes;
        bad[8] ^= 1;
        assert_eq!(
            Conversation::restore(self.gpu, &bad, self.width),
            Err(SocietyError::Reply)
        );
        println!(
            "resume width={} interrupt=99 next=454 version=2 amount=70 accepted=social replay=equal",
            self.width
        );
    }

    fn response(&self) {
        let mut pending = self.open();
        self.step(&mut pending, &request(), 2);
        let alternative = |trust, cost| {
            let mut wills = cast();
            wills[1].resources = 100;
            wills[1].trust = trust;
            wills[1].social_cost = cost;
            self.step(&mut pending.clone(), &wills, 2)
        };
        assert_eq!(alternative(-3000, 0).act, Act::Refuse);
        assert_eq!(alternative(-1, 0).act, Act::Ask);
        assert_eq!(alternative(0, 9000).act, Act::StaySilent);
        let departure = alternative(0, 10000);
        assert_eq!((departure.act, departure.speech), (Act::Leave, None));
        assert_eq!(alternative(0, 0).act, Act::Accept);
        let mut wills = cast();
        wills[1].resources = 100;
        wills[1].obligation = 4000;
        wills[1].recollection = 1000;
        assert_eq!(self.step(&mut pending.clone(), &wills, 2).act, Act::Refuse);
        wills[1].recollection = 1001;
        assert_eq!(self.step(&mut pending.clone(), &wills, 2).act, Act::Ask);
        self.unconfirmed(pending);
    }

    fn unconfirmed(&self, mut branch: Conversation) {
        let mut wills = cast();
        wills[0].listening = false;
        wills[1].resources = 100;
        let answer = self.step(&mut branch.clone(), &wills, 2);
        assert_eq!(answer.act, Act::Accept);
        assert_eq!(answer.agreement(), None);
        assert_eq!(answer.witness(17).unwrap().hearing, Hearing::Absent);
        wills[1].intent = Intention::Leave;
        assert_eq!(self.step(&mut branch, &wills, 2).act, Act::Leave);
        assert_eq!(branch.awaiting(), None);
        let retry = self.step(&mut branch, &request(), 2);
        assert_eq!(retry.reason(17), Some(Reason::Departed));
        assert_eq!(retry.act, Act::StaySilent);
    }

    fn crowded(&self) {
        let ids = [17, 0, 99, 1, 2, 3, 4, 5];
        let mut branch = Conversation::open(self.gpu, START, &ids, self.width).unwrap();
        let positions: Vec<_> = (0..100)
            .map(|person| Presence {
                person,
                place: 42,
                position: 3,
                attentive: true,
            })
            .collect();
        let mut wills = ids.map(Will::idle);
        wills[0].intent = Intention::Tell {
            listener: None,
            about: 99,
        };
        wills[1].intent = Intention::Tell {
            listener: None,
            about: 17,
        };
        let answer = branch
            .advance(self.gpu, scene(&positions), &wills, self.width)
            .unwrap();
        assert_eq!(answer.speaker, Some(0));
        assert_eq!(answer.reason(17), Some(Reason::Outbid));
        assert_eq!(answer.witness(98).unwrap().mentioned, Some(17));
        assert_eq!(answer.witness(100), None);
    }

    fn limits(&self) {
        let excessive = [0, 1, 2, 3, 4, 5, 6, 7, 8];
        assert!(Conversation::open(self.gpu, START, &excessive, self.width).is_err());
        let overflow = SceneV1 {
            origin: u32::MAX,
            ..START
        };
        assert_eq!(
            Conversation::open(self.gpu, overflow, &CAST, self.width),
            Err(SocietyError::Refused(Refusal::Range))
        );
        let mut branch = self.open();
        let root = branch.save();
        let mut invalid = request();
        invalid[0].intent = Intention::Ask {
            listener: Some(17),
            about: 99,
        };
        let fail = |input: &[Will<'_>]| {
            branch
                .clone()
                .advance(self.gpu, scene(&people(2)), input, self.width)
        };
        assert_eq!(fail(&invalid), Err(SocietyError::Refused(Refusal::Invalid)));
        let expired = Proposal { due: 448, ..CREDIT };
        invalid[0].intent = Intention::Request {
            creditor: 0,
            proposal: expired,
        };
        assert_eq!(fail(&invalid), Err(SocietyError::Refused(Refusal::Time)));
        assert!(
            branch
                .advance(self.gpu, scene(&people(2)[..2]), &request(), self.width)
                .is_err()
        );
        assert_eq!(branch.save(), root);
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let check = Probe { gpu: &gpu, width };
        check.question();
        check.distance();
        check.unheard();
        check.interrupt();
        check.response();
        check.crowded();
        check.limits();
    }
}
