//! Private proof for one financed meal and the next request. The world owner
//! replays these commands to compare the receipts of each continuation.
use hermeneutic_core::{
    LocalGpu,
    listeners::{Acoustics, Presence},
    loans::{Action, Command, Contract, Receipt},
    rumors::Rumors,
    scene::Act,
    staging::{Capture, Input, Scope},
    turns::{Conversation, SceneV1, Will},
    world_map::{Building, Route, Scenario, WorldMap},
};

#[path = "social/employment.rs"]
mod employment;
#[path = "social/market.rs"]
mod market;
#[path = "social/news.rs"]
mod news;
#[path = "social/proof.rs"]
mod proof;
use proof::{fields, record};
#[path = "social/purchase.rs"]
mod purchase;

const DAY: u32 = 86_400;
const DUE: u32 = 6 * DAY - 1;
const SALE: u32 = 3 * DAY;

pub(super) struct Social {
    pub day3: Vec<u8>,
    pub prefix: Vec<u8>,
    pub archive: Vec<u8>,
    pub cash: u32,
    pub creditor: u32,
    pub payroll: u32,
    pub wage: u32,
    pub debt: u32,
    pub refused: bool,
    pub quote: u32,
    pub judgment: i32,
    pub tone: u32,
    pub listeners: u32,
}

struct Run<'a> {
    gpu: &'a LocalGpu,
    width: u32,
    branch: u64,
}

fn map() -> WorldMap<'static> {
    const ROADS: [Route; 2] = [
        Route {
            id: 1,
            from: 3,
            to: 1,
            seconds: 8,
        },
        Route {
            id: 2,
            from: 1,
            to: 3,
            seconds: 8,
        },
    ];
    const HOME: Building = Building {
        id: 1,
        place: 3,
        capacity: 300,
    };
    let scenario = Scenario {
        population: 100,
        crisis: false,
    };
    WorldMap::import(&[3, 1], &[HOME], &ROADS, scenario).unwrap()
}

const fn person(person: u32, place: u32) -> Presence {
    Presence {
        person,
        place,
        position: 1,
        attentive: true,
    }
}

fn room(people: &[Presence]) -> Acoustics<'_> {
    Acoustics {
        map: map(),
        people,
        barriers: &[],
        noise: 0,
    }
}

impl Run<'_> {
    fn scene(&self, at: u32, cast: &[u32]) -> Conversation {
        let scene = SceneV1 {
            id: at,
            origin: at,
            step: 1,
            tick: 0,
            fact: 1,
            seed: 11,
        };
        Conversation::open(self.gpu, scene, cast, self.width).unwrap()
    }

    fn input<'a>(&self, at: u32, people: &'a [Presence], wills: &'a [Will<'a>]) -> Input<'a> {
        let scope = Scope {
            branch: self.branch,
            revision: at.into(),
        };
        Input {
            scene: room(people),
            scope,
            wills,
        }
    }

    fn post(&self, loan: &mut Contract, at: u32, actor: u32, action: Action) -> Receipt {
        let revision = loan.state().revision;
        let command = Command {
            id: revision,
            revision,
            at,
            actor,
            action,
        };
        loan.post(self.gpu, command, self.width).unwrap()
    }
}

fn verify(state: hermeneutic_core::loans::State, keep: bool) {
    let balances = (
        state.debtor_cash,
        state.creditor_cash,
        state.payroll,
        state.debt,
    );
    assert_eq!(state.overdue, !keep);
    assert_eq!(state.debt, state.right);
    if keep {
        assert_eq!(balances, (5, 15, 0, 0));
        assert_eq!((state.paid_at, state.first_late), (Some(DUE), None));
    } else {
        assert_eq!(balances, (5, 10, 5, 5));
        assert_eq!((state.paid_at, state.first_late), (None, Some(6 * DAY)));
    }
}

pub(super) fn play(gpu: &LocalGpu, width: u32, keep: bool, report: bool) -> Social {
    let mut run = Run {
        gpu,
        width,
        branch: 1,
    };
    let (mut loan, day3) = run.purchase();
    let job = run.start(loan.state());
    run.post(&mut loan, 5 * DAY + 99, 7, Action::Review);
    let prefix = loan.save();
    let mut branch = Contract::reopen(gpu, &prefix, width).unwrap();
    assert_eq!(branch, loan);
    if keep {
        run.branch = 2;
    }
    let mut archive = Vec::new();
    let visit = run.shift(job, &mut branch, keep, &mut archive);
    let wage = visit.production.map_or(0, |p| p.paid);
    let payment = run.post(&mut branch, DUE, 7, Action::Decide { protected: 1 });
    let state = run.post(&mut branch, 6 * DAY, 7, Action::Review).state;
    verify(state, keep);
    record(&mut archive, &branch.save());
    let news = run.news(&branch, report, &mut archive, (payment, visit));
    let answer = run.negotiate(&news, state.creditor_cash, &mut archive);
    Social {
        day3,
        prefix,
        archive,
        cash: state.debtor_cash,
        creditor: state.creditor_cash,
        payroll: state.payroll,
        wage,
        debt: state.debt,
        refused: answer.act == Act::Refuse,
        quote: answer.price,
        judgment: news.state().judgment.revised.shown,
        tone: answer.tone,
        listeners: answer.listeners,
    }
}
