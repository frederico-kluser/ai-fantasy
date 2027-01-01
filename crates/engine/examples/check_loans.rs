//! One financed meal, a missed deadline and two independent private readings.
use hermeneutic_core::{
    LocalGpu, Refusal,
    appraisal::Mind,
    clock::{Clock, Event, Resolution},
    goals::{
        Alternative, Evidence, Goal, Method, Observed, Outcome as Step, Permit, Situation, View,
    },
    listeners::{Acoustics, Presence},
    loans::{
        Action, Address, Change, Command, Contract, Delivery, Notice, Opening, Opinion, Outcome,
        Receipt,
    },
    pickup::{Account, Action as Buy, Ledger, Offer, Operation},
    resident::Need,
    scene::Act,
    society::{Program, SocietyError},
    trade::Terms,
    turns::{Agreement, Conversation, Intention, Proposal, SceneV1, Will},
    world_map::{Scenario, WorldMap},
};

const SHOP: Offer = Offer {
    id: 10,
    revision: 3,
    place: 1,
    price: 5,
    opens: 10,
    closes: 700,
    stock: 1,
    seller: 9,
};
const FOOD: Proposal = Proposal {
    account: 7,
    good: 10,
    quantity: 1,
    amount: 5,
    due: 300,
};
const AUTO: Action = Action::Decide { protected: 0 };
const KEY: Address = Address {
    observer: 9,
    evaluated: 7,
    proposition: 0x4_0000_0001,
};

fn map() -> WorldMap<'static> {
    let scenario = Scenario {
        population: 10,
        crisis: false,
    };
    WorldMap::import(&[1], &[], &[], scenario).unwrap()
}

fn alternative() -> Alternative {
    Alternative {
        id: 10,
        revision: 3,
        method: Method::Buy,
        place: 1,
        opens: 10,
        closes: 700,
        service: 1,
        price: 5,
        benefit: 7000,
        commitment: 0,
        effort: 0,
        risk: 0,
        known_method: true,
        known_means: true,
        access: true,
        reservation: None,
    }
}

fn account(actor: u32, cash: u32) -> Account {
    Account {
        actor,
        cash,
        hunger: Need {
            points: 8000,
            remainder: 17,
        },
    }
}
fn op(id: u32, action: Buy<'_>) -> Operation<'_> {
    Operation {
        id,
        actor: 7,
        revision: 3,
        action,
    }
}
fn cmd(id: u32, at: u32, actor: u32, action: Action) -> Command {
    Command {
        id,
        at,
        actor,
        revision: id,
        action,
    }
}
fn evidence(id: u32, at: u32, change: Change) -> Notice {
    Notice {
        id,
        at,
        address: KEY,
        change,
    }
}
fn check(c: &Contract, cash: [u32; 3], outstanding: u32) {
    let s = c.state();
    assert_eq!([s.debtor_cash, s.creditor_cash, s.payroll], cash);
    assert_eq!((s.debt, s.right), (outstanding, outstanding));
}

struct Run<'a>(&'a LocalGpu, u32);

impl Run<'_> {
    fn grant(&self, event: Event) -> Resolution {
        let clock = Clock {
            seed: 91,
            now: event.start,
            cursor: 0,
            events: vec![event],
        };
        let tick = self
            .0
            .advance_pages(&clock, event.due, &[], self.1)
            .unwrap()
            .tick;
        tick.resolved[0]
    }

    fn permit(&self) -> Permit {
        let goal = Goal::new(Situation {
            objective: 101,
            actor: 7,
            place: 1,
            at: 40,
            funds: 5,
            hunger: account(7, 5).hunger,
        });
        let reaction = Mind::new(7, [0; 10])
            .advance(self.0, 40, &[], self.1)
            .unwrap();
        let view = View {
            map: map(),
            map_revision: 1,
            alternatives: &[alternative()],
            reaction: &reaction,
            review_at: 750,
        };
        let plan = goal.plan(self.0, view, self.1).unwrap();
        let grant = self.grant(plan.event());
        let observed = Observed {
            offer: alternative(),
            reservation: None,
            available: true,
            access: true,
        };
        let facts = Evidence {
            map: map(),
            funds: 5,
            interrupted: false,
            observed: Some(observed),
        };
        let Step::Authorized(p) = plan.execute(self.0, grant, facts, self.1).unwrap() else {
            panic!("service not authorized")
        };
        p
    }

    fn talk(&self, id: u32, origin: u32, proposal: Proposal) -> Agreement {
        let cast = [7, 9];
        let scene = SceneV1 {
            id,
            origin,
            step: 1,
            tick: 0,
            fact: 1,
            seed: 11,
        };
        let mut dialogue = Conversation::open(self.0, scene, &cast, self.1).unwrap();
        let people = cast.map(|person| Presence {
            person,
            place: 1,
            position: person,
            attentive: true,
        });
        let room = Acoustics {
            map: map(),
            people: &people,
            barriers: &[],
            noise: 0,
        };
        let mut request = cast.map(Will::idle);
        request[0].intent = Intention::Request {
            creditor: 9,
            proposal,
        };
        request[0].urgency = 7200;
        let first = dialogue.advance(self.0, room, &request, self.1).unwrap();
        assert_eq!(first.act, Act::Request);
        let mut response = cast.map(Will::idle);
        response[1].resources = 10;
        let second = dialogue.advance(self.0, room, &response, self.1).unwrap();
        assert_eq!(second.act, Act::Accept);
        second.agreement().unwrap()
    }

    fn purchase(&self, ledger: &Ledger, permit: &Permit) -> Ledger {
        let terms = Terms::Credit { due: 300 };
        let hold = op(
            30,
            Buy::Reserve {
                permit,
                until: 120,
                terms,
            },
        );
        let held = ledger.advance(self.0, 110, &[hold], self.1).unwrap();
        let paid = held
            .advance(self.0, 111, &[op(31, Buy::Pay(30))], self.1)
            .unwrap();
        let pending = paid.receipt(30).unwrap().claim.unwrap().pending.unwrap();
        let grant = self.grant(pending);
        let collect = op(
            32,
            Buy::Collect {
                order: 30,
                grant,
                place: 1,
                access: true,
            },
        );
        paid.advance(self.0, 112, &[collect], self.1).unwrap()
    }

    fn issue(&self) -> Contract {
        let people = [account(7, 5), account(9, 10), account(8, 5)];
        let open = Ledger::open(self.0, SHOP, &people, self.1).unwrap();
        let permit = self.permit();
        let cost = op(29, Buy::Send { to: 8, amount: 3 });
        let ledger = open.advance(self.0, 50, &[cost], self.1).unwrap();
        let a = self.talk(4, 90, FOOD);
        let opening = Opening {
            ledger: &ledger,
            employer: 8,
        };
        let mut book = Contract::promise(self.0, a, opening, self.1).unwrap();
        check(&book, [2, 10, 8], 0);
        assert_eq!(book.origin(), KEY.proposition);
        assert_eq!(book.state().delivered_at, None);
        let gone = book.post(self.0, cmd(1, 100, 7, Action::Pay(1)), self.1);
        assert_eq!(gone, Err(SocietyError::Refused(Refusal::Missing)));
        let sale = self.purchase(&ledger, &permit);
        let delivery = |collection| Delivery {
            ledger: sale.clone(),
            order: 30,
            collection,
        };
        let no = book.deliver(self.0, delivery(31), self.1);
        assert_eq!(no, Err(SocietyError::Refused(Refusal::Conflict)));
        check(&book, [2, 10, 8], 0);
        let issued = book.deliver(self.0, delivery(32), self.1).unwrap();
        assert_eq!(issued.delivered_at, Some(112));
        let again = book.deliver(self.0, delivery(32), self.1);
        assert_eq!(again, Err(SocietyError::Refused(Refusal::Duplicate)));
        check(&book, [2, 10, 8], 5);
        assert_eq!(book.sale(), Some((30, 32)));
        println!(
            "promise width={} heard=0 delivered=112 debt=5 right=5 cash=2/10/8",
            self.1
        );
        book
    }

    fn post(&self, c: &mut Contract, command: Command) -> Receipt {
        c.post(self.0, command, self.1).unwrap()
    }

    fn late(&self, c: &Contract) -> Contract {
        let mut partial = c.clone();
        let pay = cmd(1, 180, 7, Action::Pay(2));
        let original = self.post(&mut partial, pay);
        check(&partial, [0, 12, 8], 3);
        let mut branch = Contract::reopen(self.0, &partial.save(), self.1).unwrap();
        assert_eq!(branch, partial);
        let decision = self.post(&mut branch, cmd(2, 300, 7, AUTO));
        assert_eq!(decision.outcome, Outcome::Deferred);
        assert_eq!(decision.state.first_late, None);
        let wage = self.post(&mut branch, cmd(3, 301, 8, Action::Wage(3)));
        assert_eq!(wage.state.first_late, Some(301));
        assert!(wage.state.overdue);
        let last = cmd(4, 302, 7, Action::Pay(3));
        let paid = self.post(&mut branch, last);
        assert_eq!(paid.state.paid_at, Some(302));
        assert_eq!(paid.state.first_late, Some(301));
        assert!(!paid.state.overdue);
        check(&branch, [0, 15, 5], 0);
        let after = branch.save();
        assert_eq!(self.post(&mut branch, last), paid);
        assert_eq!(self.post(&mut branch, pay), original);
        assert_eq!(branch.save(), after);
        let conflict = branch.post(self.0, cmd(1, 180, 7, Action::Pay(1)), self.1);
        assert_eq!(conflict, Err(SocietyError::Refused(Refusal::Duplicate)));
        assert_eq!(branch.save(), after);
        println!(
            "partial width={} left=3 late=301 paid=302 replay=equal cash=0/15/5",
            self.1
        );
        partial
    }

    fn futures(&self, c: &Contract) {
        let mut kept = Contract::reopen(self.0, &c.save(), self.1).unwrap();
        let mut lost = kept.clone();
        self.post(&mut kept, cmd(1, 299, 8, Action::Wage(3)));
        self.post(&mut lost, cmd(1, 299, 9, Action::Review));
        let mut essential = kept.clone();
        let try_pay = cmd(2, 300, 7, AUTO);
        let choice = self.post(&mut kept, try_pay);
        assert_eq!(choice.outcome, Outcome::Settled);
        assert_eq!(choice.state.first_late, None);
        check(&kept, [0, 15, 5], 0);
        let limited = cmd(2, 300, 7, Action::Decide { protected: 1 });
        assert_eq!(
            self.post(&mut essential, limited).outcome,
            Outcome::Deferred
        );
        assert_eq!(self.post(&mut lost, try_pay).outcome, Outcome::Deferred);
        let late = self.post(&mut lost, cmd(3, 310, 9, Action::Review));
        assert_eq!(late.state.first_late, Some(301));
        check(&lost, [2, 10, 8], 5);
        self.private(&lost);
    }

    fn renewal(&self, partial: &Contract) {
        let a = self.talk(
            8,
            310,
            Proposal {
                amount: 3,
                due: 450,
                ..FOOD
            },
        );
        let mut branch = partial.clone();
        let extend = cmd(2, a.at(), 9, Action::Extend(a));
        let stale = Command {
            revision: 1,
            ..extend
        };
        let reject = branch.post(self.0, stale, self.1);
        assert_eq!(reject, Err(SocietyError::Refused(Refusal::Conflict)));
        let no = branch.post(self.0, Command { actor: 8, ..extend }, self.1);
        assert_eq!(no, Err(SocietyError::Refused(Refusal::Denied)));
        let yes = self.post(&mut branch, extend);
        assert_eq!(yes.amendment, Some(a.acceptance()));
        assert_eq!(yes.state.due, 450);
        assert_eq!(yes.state.first_late, Some(301));
        assert!(!yes.state.overdue);
        assert_eq!(self.post(&mut branch, extend), yes);
        check(&branch, [0, 12, 8], 3);
        assert_eq!(
            Contract::reopen(self.0, &branch.save(), self.1).unwrap(),
            branch
        );
    }

    fn private(&self, book: &Contract) {
        let other = Address { observer: 8, ..KEY };
        let mut baker = Opinion::open(self.0, KEY, 9, -2000, self.1).unwrap();
        let mut neighbor = Opinion::open(self.0, other, 9, -2000, self.1).unwrap();
        let missed = evidence(1, 310, Change::Missed);
        let seen = baker.receive(self.0, missed, self.1).unwrap();
        assert_eq!(seen.delta, -1200);
        assert_eq!(seen.judgment.revised.answer, Act::Refuse);
        assert_eq!(neighbor.state().revised.answer, Act::Accept);
        let heard = Notice {
            address: other,
            ..missed
        };
        neighbor.receive(self.0, heard, self.1).unwrap();
        let control = neighbor.save();
        let excuse = evidence(2, 320, Change::Explained);
        let revised = baker.receive(self.0, excuse, self.1).unwrap();
        assert_eq!(revised.delta, 900);
        assert_eq!(revised.judgment.revised.contribution, -300);
        assert_eq!(revised.judgment.revised.answer, Act::Accept);
        assert_eq!(revised.judgment.legacy.shown, -5000);
        assert_eq!(revised.judgment.legacy.answer, Act::Refuse);
        assert!(!revised.judgment.forgiven);
        assert_eq!(baker.receive(self.0, excuse, self.1).unwrap().delta, 0);
        let wrong = neighbor.receive(self.0, excuse, self.1);
        assert_eq!(wrong, Err(SocietyError::Refused(Refusal::Denied)));
        assert_eq!(neighbor.save(), control);
        assert_eq!(neighbor.state().revised.shown, -3200);
        self.repair(baker, book);
        println!(
            "private width={} legacy=-5000 revised=-2300 delta=900 neighbor=-3200 unpaid=5",
            self.1
        );
    }

    fn repair(&self, baker: Opinion, book: &Contract) {
        let mut reader = Opinion::reopen(self.0, &baker.save(), self.1).unwrap();
        assert_eq!(reader.state(), baker.state());
        let pardon = evidence(3, 321, Change::Forgiven);
        let forgave = reader.receive(self.0, pardon, self.1).unwrap();
        assert!(forgave.judgment.forgiven);
        assert!(forgave.judgment.moral_debt);
        assert_eq!(forgave.delta, 0);
        check(book, [2, 10, 8], 5);
        let repair = evidence(4, 340, Change::Repaired);
        let done = reader.receive(self.0, repair, self.1).unwrap();
        assert!(done.judgment.hurt);
        assert!(!done.judgment.moral_debt);
        assert_eq!(done.judgment.stable, -2000);
        assert_eq!(done.judgment.revised.contribution, 500);
        check(book, [2, 10, 8], 5);
        let mut low = Opinion::open(self.0, KEY, 9, -9500, self.1).unwrap();
        let worst = low
            .receive(self.0, evidence(1, 310, Change::Missed), self.1)
            .unwrap();
        assert_eq!(worst.judgment.revised.total, -10700);
        assert_eq!(worst.judgment.revised.shown, -10000);
        let correction = evidence(2, 320, Change::Explained);
        let best = low.receive(self.0, correction, self.1).unwrap();
        assert_eq!(best.delta, 900);
        assert_eq!(best.judgment.revised.shown, -9800);
    }

    fn limits(&self, book: &Contract) {
        let mut c = book.clone();
        let mut reject =
            |cmd, why| assert_eq!(c.post(self.0, cmd, self.1), Err(SocietyError::Refused(why)));
        reject(cmd(1, 200, 8, Action::Pay(1)), Refusal::Denied);
        reject(cmd(1, 200, 7, Action::Pay(5)), Refusal::Funds);
        reject(cmd(1, 200, 7, Action::Pay(6)), Refusal::Range);
        reject(cmd(1, 111, 7, Action::Pay(1)), Refusal::Time);
        reject(cmd(1, 200, 7, AUTO), Refusal::Time);
        reject(cmd(1, 200, 8, Action::Wage(u32::MAX)), Refusal::Funds);
        assert_eq!(&c, book);
        let mut damaged = c.save();
        damaged[33] ^= 1;
        assert_eq!(
            Contract::reopen(self.0, &damaged, self.1),
            Err(SocietyError::Reply)
        );
        let full = self.0.resolve(Program::Loans, &[0; 1364], self.1);
        assert_eq!(full, Err(SocietyError::Refused(Refusal::Capacity)));
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let run = Run(&gpu, width);
        let issued = run.issue();
        let partial = run.late(&issued);
        run.renewal(&partial);
        run.futures(&issued);
        run.limits(&issued);
    }
}
