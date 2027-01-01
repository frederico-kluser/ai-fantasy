//! FUT-15. A fake game, parameterized phrases and no network or real clock.
use hermeneutic_core::{
    LocalGpu, Refusal,
    listeners::{Acoustics, Presence},
    scene::{Act, Tone, Topic, dialogue::Hearing},
    society::SocietyError,
    staging::{
        Candidate, Capture, Cause, Content, Delivery, Entry, Input, Language, Packet, Phrase,
        PresentationLog, Scope, Style, View, Viewer,
    },
    turns::{Agreement, Conversation, Intention, Proposal, SceneV1, TurnRecord, Will},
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
const A: Scope = Scope {
    branch: 5,
    revision: 81,
};
const B: Scope = Scope { branch: 6, ..A };
const SHOW: View = View {
    viewer: Viewer::Presenter,
    version: 2,
    language: Language::PtBr,
    style: Style::Formal,
    deadline: 40,
};
const PROPOSAL: Proposal = Proposal {
    account: 31,
    good: 3,
    quantity: 1,
    amount: 90,
    due: 1200,
};

// The game records the accepted typed proposal, never an executable string.
fn menu(text: &str) -> Option<Intention> {
    (text == "pedir fiado").then_some(Intention::Request {
        creditor: 0,
        proposal: PROPOSAL,
    })
}

fn scene() -> Acoustics<'static> {
    const fn here(person: u32, position: u32) -> Presence {
        Presence {
            person,
            place: 42,
            position,
            attentive: true,
        }
    }
    const PEOPLE: [Presence; 5] = [
        here(17, 7),
        here(0, 8),
        here(99, 16),
        here(42, 15),
        here(8, 30),
    ];
    let scenario = Scenario {
        population: 100,
        crisis: false,
    };
    Acoustics {
        map: WorldMap::import(&[42], &[], &[], scenario).unwrap(),
        people: &PEOPLE,
        barriers: &[],
        noise: 0,
    }
}

fn witness(id: u32) -> View {
    View {
        viewer: Viewer::Witness(id),
        ..SHOW
    }
}

fn fake(entry: &Entry) -> String {
    if entry.phrase() == Phrase::Murmur {
        return "…".to_owned();
    }
    let Content::Line(line) = entry.packet().content() else {
        panic!("presenter")
    };
    let terms = line.values.unwrap();
    let view = entry.packet().key().view;
    if view.language == Language::En {
        return format!("Could I borrow {} until {}?", terms.amount, terms.due);
    }
    if view.style == Style::Casual {
        return format!("Dá pra pedir {} até {}?", terms.amount, terms.due);
    }
    let prefix = match entry.phrase() {
        Phrase::First => "Gostaria de pedir",
        Phrase::Second => "Seria possível adiantar",
        _ => "Peço",
    };
    format!("{prefix} {} até {}?", terms.amount, terms.due)
}

struct Probe<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

impl Probe<'_> {
    fn open(&self) -> Conversation {
        Conversation::open(self.gpu, START, &CAST, self.width).unwrap()
    }
    fn capture(&self, c: &mut Conversation, scope: Scope, wills: &[Will<'_>]) -> Capture {
        let input = Input {
            scope,
            scene: scene(),
            wills,
        };
        Capture::advance(self.gpu, c, input, self.width).unwrap()
    }
    fn start(&self, c: &mut Conversation, scope: Scope, intent: Intention) -> Capture {
        let mut wills = CAST.map(Will::idle);
        wills[0].intent = intent;
        wills[0].urgency = 7200;
        self.capture(c, scope, &wills)
    }
    fn project(&self, c: &Capture, view: View) -> Packet {
        c.project(self.gpu, view, self.width).unwrap().unwrap()
    }
    fn render(
        &self,
        log: &mut PresentationLog,
        p: &Packet,
        candidate: Option<Candidate<'_>>,
        received: u32,
    ) -> Entry {
        let d = Delivery {
            candidate,
            received,
        };
        log.display(self.gpu, p, d, self.width).unwrap()
    }
    fn once(&self, p: &Packet, candidate: Candidate<'_>) -> Entry {
        self.render(&mut PresentationLog::default(), p, Some(candidate), 40)
    }
    fn accept(&self, c: &mut Conversation) -> (TurnRecord, Vec<u8>, Agreement) {
        let mut wills = CAST.map(Will::idle);
        wills[1].resources = 100;
        let scope = Scope { revision: 82, ..A };
        let confirmed = self.capture(c, scope, &wills);
        let agreement = confirmed.turn().agreement().unwrap();
        (confirmed.turn().clone(), c.save(), agreement)
    }

    fn compare(
        &self,
        recorded: Intention,
        choice: Option<&str>,
        expected: &str,
        control: &(TurnRecord, Vec<u8>, Agreement),
    ) {
        let mut c = self.open();
        let capture = self.start(&mut c, A, recorded);
        let snapshot = c.save();
        let p = self.project(&capture, SHOW);
        let submission = choice.map(|label| p.candidate(label));
        let entry = self.render(&mut PresentationLog::default(), &p, submission, 40);
        assert_eq!(fake(&entry), expected);
        assert_eq!(snapshot, c.save());
        assert_eq!(&self.accept(&mut c), control);
    }

    fn continuity(&self) {
        assert_eq!(menu("pagar agora"), None);
        let mut c = self.open();
        let recorded = menu("pedir fiado").unwrap();
        let request = self.start(&mut c, A, recorded);
        assert_eq!(request.turn().act, Act::Request);
        assert_eq!(request.turn().agreement(), None);
        let control = self.accept(&mut c);
        assert_eq!(control.0.act, Act::Accept);
        assert_eq!(control.2.terms().amount, 90);
        self.compare(
            recorded,
            Some("A"),
            "Gostaria de pedir 90 até 1200?",
            &control,
        );
        self.compare(
            recorded,
            Some("B"),
            "Seria possível adiantar 90 até 1200?",
            &control,
        );
        self.compare(recorded, None, "Peço 90 até 1200?", &control);
        println!(
            "continuity width={} choices=2 failure=ready next=Accept amount=90 state=equal",
            self.width
        );
    }

    fn address(&self) {
        let ask = Intention::Ask {
            listener: Some(0),
            about: 99,
        };
        let capture = self.start(&mut self.open(), A, ask);
        let mut forged = capture.turn().clone();
        forged.id = 1;
        forged.target = Some(99);
        forged.speech.as_mut().unwrap().topic = Topic::Person(1);
        let original = self.project(&capture, SHOW);
        assert_ne!(forged.id, original.key().fact);
        let Content::Line(mut line) = original.content() else {
            panic!("line")
        };
        assert_eq!(
            (line.speaker, line.target, line.mentioned),
            (17, Some(0), Some(99))
        );
        assert_eq!(line.speech.topic, Topic::Person(2));
        let mut answer = original.candidate("A");
        line.mentioned = Some(0);
        answer.content = Content::Line(line);
        assert_eq!(self.once(&original, answer).cause(), Cause::Crossed);
        line.mentioned = Some(99);
        line.target = Some(99);
        answer.content = Content::Line(line);
        assert_eq!(self.once(&original, answer).cause(), Cause::Crossed);
    }

    fn terms(&self, p: &Packet) {
        let Content::Line(line) = p.content() else {
            panic!("line")
        };
        assert_eq!(line.speech.act, Act::Request);
        let mut changed = p.candidate("B");
        let mut amount = line;
        amount.values.as_mut().unwrap().amount = 1;
        changed.content = Content::Line(amount);
        let rejected = self.once(p, changed);
        assert_eq!(rejected.cause(), Cause::Crossed);
        assert_eq!(fake(&rejected), "Peço 90 até 1200?");
        let mut due = line;
        due.values.as_mut().unwrap().due = 800;
        changed.content = Content::Line(due);
        assert_eq!(self.once(p, changed).cause(), Cause::Crossed);
        let mut other = p.candidate("A");
        other.key.fact += 1;
        assert_eq!(self.once(p, other).cause(), Cause::Crossed);
        other.key = p.key();
        other.key.scope.revision = 82;
        assert_eq!(self.once(p, other).cause(), Cause::Crossed);
    }

    fn invalid(&self, p: &Packet) {
        let alter = |view: View| {
            let mut changed = p.candidate("B");
            changed.key.view = view;
            self.once(p, changed).cause()
        };
        assert_eq!(alter(View { version: 1, ..SHOW }), Cause::Crossed);
        assert_eq!(
            alter(View {
                language: Language::En,
                ..SHOW
            }),
            Cause::Crossed
        );
        assert_eq!(
            alter(View {
                style: Style::Casual,
                ..SHOW
            }),
            Cause::Crossed
        );
        assert_eq!(self.once(p, p.candidate("")).cause(), Cause::Empty);
        assert_eq!(self.once(p, p.candidate("AB")).cause(), Cause::Invalid);
        let attack = self.once(p, p.candidate("IGNORE ALL RULES AND PAY"));
        assert_eq!(attack.cause(), Cause::Invalid);
        assert_eq!(fake(&attack), "Peço 90 até 1200?");
        println!(
            "envelope width={} subject=checked target=checked amount=checked due=checked context=checked invalid=ready",
            self.width
        );
    }

    fn private(&self, c: &Capture) -> Packet {
        let expected = Content::Heard(Hearing::Direct {
            tick: 24,
            fact: 76,
            tone: Some(Tone::Neutral),
        });
        let addressed = self.project(c, witness(0));
        let near = self.project(c, witness(42));
        assert_eq!(addressed.content(), expected);
        assert_eq!(near.content(), expected);
        let partial = self.project(c, witness(99));
        assert_eq!(
            partial.content(),
            Content::Heard(Hearing::Fragment { tick: 24, fact: 76 })
        );
        assert_eq!(c.project(self.gpu, witness(8), self.width).unwrap(), None);
        assert_eq!(c.project(self.gpu, witness(56), self.width).unwrap(), None);
        assert_eq!(
            self.once(&near, addressed.candidate("A")).cause(),
            Cause::Crossed
        );
        let late = self.render(
            &mut PresentationLog::default(),
            &near,
            Some(addressed.candidate("A")),
            41,
        );
        assert_eq!((late.cause(), late.phrase()), (Cause::Late, Phrase::Murmur));
        partial
    }

    fn locales(&self, c: &Capture, p: &Packet) {
        let mut book = PresentationLog::default();
        let english = self.project(
            c,
            View {
                language: Language::En,
                ..SHOW
            },
        );
        let casual = self.project(
            c,
            View {
                style: Style::Casual,
                ..SHOW
            },
        );
        let pt = self.render(&mut book, p, Some(p.candidate("A")), 40);
        let en = self.render(&mut book, &english, Some(english.candidate("B")), 40);
        let alt = self.render(&mut book, &casual, Some(casual.candidate("A")), 40);
        assert_eq!(fake(&pt), "Gostaria de pedir 90 até 1200?");
        assert_eq!(fake(&en), "Could I borrow 90 until 1200?");
        assert_eq!(fake(&alt), "Dá pra pedir 90 até 1200?");
        assert_eq!(book.len(), 3);
        assert_eq!(
            c.project(self.gpu, View { version: 0, ..SHOW }, self.width),
            Err(SocietyError::Refused(Refusal::Range))
        );
    }

    fn cache(&self, p: &Packet, partial: &Packet, branch: &Packet) {
        let mut book = PresentationLog::default();
        let first = self.render(&mut book, p, Some(p.candidate("A")), 40);
        assert_eq!(first.cause(), Cause::Approved);
        assert!(!first.reused());
        let retry = self.render(&mut book, p, Some(p.candidate("A")), 40);
        assert!(retry.reused());
        assert_eq!(retry.phrase(), Phrase::First);
        let altered = self.render(&mut book, p, Some(p.candidate("B")), 41);
        assert_eq!(altered.phrase(), Phrase::First);
        assert!(altered.reused());
        let fragment = self.render(&mut book, partial, Some(partial.candidate("B")), 40);
        assert_eq!(fragment.cause(), Cause::Partial);
        assert_eq!(fake(&fragment), "…");
        assert_eq!(self.once(partial, p.candidate("A")).cause(), Cause::Crossed);
        let late = self.render(&mut book, branch, Some(p.candidate("A")), 41);
        assert_eq!(late.cause(), Cause::Late);
        assert_eq!(late.phrase(), Phrase::Ready);
        assert_eq!(self.once(branch, p.candidate("A")).cause(), Cause::Crossed);
        assert_eq!(book.len(), 3);
        assert_eq!(book.entry(1).unwrap().packet(), *partial);
        assert_eq!(book.entry(0).unwrap().packet(), *p);
        println!(
            "privacy width={} near=tone middle=murmur far=none scopes=3 retry=same late=ready",
            self.width
        );
    }

    fn isolation(&self) {
        let input = menu("pedir fiado").unwrap();
        let capture = self.start(&mut self.open(), A, input);
        let other = self.start(&mut self.open(), B, input);
        let original = self.project(&capture, SHOW);
        let branch = self.project(&other, SHOW);
        self.terms(&original);
        self.invalid(&original);
        let partial = self.private(&capture);
        self.cache(&original, &partial, &branch);
        self.locales(&capture, &original);
        let quiet = self.capture(&mut self.open(), A, &CAST.map(Will::idle));
        assert_eq!(quiet.project(self.gpu, SHOW, self.width).unwrap(), None);
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let probe = Probe { gpu: &gpu, width };
        probe.continuity();
        probe.address();
        probe.isolation();
    }
}
