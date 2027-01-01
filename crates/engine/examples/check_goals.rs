//! A shop's closing time, a blocked home and a one-way street.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    appraisal::{Mind, Reaction},
    clock::{Clock, Resolution},
    goals::{
        Alternative, Evidence, Exclusion, Goal, Method, Observed, Outcome, Plan, Reservation,
        Review, Situation, Stage, View,
    },
    resident::Need,
    society::SocietyError,
    world_map::{Route, Scenario, WorldMap},
};

fn shop(id: u32, place: u32, price: u32, service: u32) -> Alternative {
    Alternative {
        id,
        place,
        price,
        service,
        revision: 3,
        method: Method::Buy,
        opens: 0,
        closes: 700,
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

fn origin() -> Goal {
    Goal::new(Situation {
        objective: 11,
        actor: 7,
        place: 1,
        at: 100,
        hunger: Need {
            points: 8000,
            remainder: 17,
        },
        funds: 10,
    })
}

const fn edge(id: u32, from: u32, to: u32, seconds: u64) -> Route {
    Route {
        id,
        from,
        to,
        seconds,
    }
}
const PATHS: [Route; 6] = [
    edge(9, 1, 2, 720),
    edge(8, 1, 3, 300),
    edge(3, 1, 4, 120),
    edge(5, 4, 2, 600),
    edge(6, 3, 2, 600),
    edge(7, 2, 1, 90),
];

fn map(routes: &[Route]) -> WorldMap<'_> {
    let scenario = Scenario {
        population: 9,
        crisis: false,
    };
    WorldMap::import(&[1, 2, 3, 4], &[], routes, scenario).unwrap()
}

fn view<'a>(reaction: &'a Reaction, offers: &'a [Alternative]) -> View<'a> {
    View {
        map: map(&PATHS),
        map_revision: 1,
        alternatives: offers,
        reaction,
        review_at: 2000,
    }
}

fn far() -> Alternative {
    Alternative {
        closes: 1300,
        ..shop(11, 2, 2, 180)
    }
}

fn observed(plan: &Plan) -> Observed {
    let offer = plan.proposal().unwrap().offer;
    let reservation = offer.reservation.map(|id| Reservation {
        id,
        actor: 7,
        offer: offer.id,
        until: 1300,
    });
    Observed {
        offer,
        reservation,
        available: true,
        access: true,
    }
}

fn facts(plan: &Plan) -> Evidence<'static> {
    Evidence {
        map: map(&PATHS),
        funds: 10,
        interrupted: false,
        observed: Some(observed(plan)),
    }
}

fn review(output: Outcome, reason: Review) -> Goal {
    let Outcome::Replan(goal) = output else {
        panic!("expected a review")
    };
    assert_eq!(goal.history().last().unwrap().review, Some(reason));
    goal
}

struct Run<'a>(&'a LocalGpu, u32);

impl Run<'_> {
    fn mood(&self, at: u32) -> Reaction {
        Mind::new(7, [0; 10])
            .advance(self.0, at, &[], self.1)
            .unwrap()
    }

    fn plan(&self, goal: &Goal, view: View<'_>) -> Plan {
        goal.plan(self.0, view, self.1).unwrap()
    }

    fn resolve(&self, plan: &Plan, cursor: u64) -> Resolution {
        let event = plan.event();
        let clock = Clock {
            now: event.start,
            seed: 91,
            cursor,
            events: vec![event],
        };
        let result = self
            .0
            .advance_pages(&clock, event.due, &[], self.1)
            .unwrap();
        assert_eq!(result.tick.clock.cursor, cursor + 1);
        result.tick.resolved[0]
    }

    fn apply(&self, plan: &Plan, grant: Resolution, evidence: Evidence<'_>) -> Outcome {
        plan.execute(self.0, grant, evidence, self.1).unwrap()
    }

    fn closing(&self, r: &Reaction) {
        let mut offers = [shop(11, 2, 2, 180), shop(12, 3, 8, 120)];
        let short = self.plan(&origin(), view(r, &offers));
        assert_eq!(short.assessments()[0].result, Err(Exclusion::Closed));
        let near = short.proposal().unwrap();
        assert_eq!(
            (near.offer.id, near.itinerary.arrival, near.quote.finish),
            (12, 400, 520)
        );
        offers[0].closes = 1000;
        let long = self.plan(&origin(), view(r, &offers));
        let best = long.proposal().unwrap();
        assert_eq!(
            (best.offer.id, best.itinerary.arrival, best.quote.finish),
            (11, 820, 1000)
        );
        assert_eq!((best.quote.utility, near.quote.utility), (5900, 5780));
        assert_eq!(best.itinerary.routes, [3, 5]);
        assert_eq!(long, self.plan(&origin(), view(r, &offers)));
        offers.reverse();
        let mut reversed = PATHS;
        reversed.reverse();
        let swap = View {
            map: map(&reversed),
            ..view(r, &offers)
        };
        assert_eq!(self.plan(&origin(), swap).proposal(), Some(best));
        println!(
            "stores width={} closes=700/1000 shop=12/11 finish=520/1000 utility=5780/5900 path=3,5 repeat=equal",
            self.1
        );
    }

    fn private(&self, r: &Reaction) {
        let mut base = [0; 10];
        base[2] = 3000;
        let caution = Mind::new(7, base)
            .advance(self.0, 100, &[], self.1)
            .unwrap();
        let mut a = shop(12, 3, 8, 120);
        a.risk = 1000;
        a.opens = 500;
        let plan = self.plan(&origin(), view(&caution, &[a]));
        let q = plan.proposal().unwrap().quote;
        assert_eq!(
            (caution.goal, q.finish, q.risk, q.utility),
            (300, 620, 1030, 4650)
        );
        let mut unknown = [a, shop(13, 3, 0, 120), shop(14, 3, 0, 120)];
        unknown[0].known_method = false;
        unknown[0].method = Method::Work;
        unknown[1].known_means = false;
        unknown[1].method = Method::Ask;
        unknown[2].access = false;
        let blocked = self.plan(&origin(), view(r, &unknown));
        assert_eq!(blocked.stage(), Stage::Wait);
        assert_eq!(blocked.assessments()[0].result, Err(Exclusion::Method));
        assert_eq!(blocked.assessments()[1].result, Err(Exclusion::Means));
        assert_eq!(blocked.assessments()[2].result, Err(Exclusion::Access));
    }

    fn paused(&self, trip: &Plan) -> Resolution {
        let grant = self.resolve(trip, 0);
        let clock = Clock {
            now: 100,
            seed: 91,
            cursor: 0,
            events: vec![trip.event()],
        };
        let midway = self.0.advance_pages(&clock, 250, &[], self.1).unwrap();
        assert_eq!(midway.tick.active, [trip.event().id]);
        assert_eq!(midway.tick.clock.cursor, 0);
        let arrival = self
            .0
            .advance_pages(&midway.tick.clock, 400, &[], self.1)
            .unwrap();
        assert_eq!(arrival.tick.resolved, [grant]);
        grant
    }

    fn door(&self, r: &Reaction) {
        let mut options = [shop(20, 3, 0, 30), far()];
        options[0].method = Method::Home;
        options[1].reservation = Some(41);
        let first = self.plan(&origin(), view(r, &options));
        assert_eq!(first.proposal().unwrap().offer.method, Method::Home);
        let mut blocked = facts(&first);
        blocked.observed.as_mut().unwrap().access = false;
        let grant = self.paused(&first);
        let goal = review(self.apply(&first, grant, blocked), Review::Door);
        assert_eq!(goal.history()[0].spent, 300);
        let site = goal.situation();
        assert_eq!((site.place, site.at), (3, 400));
        assert_eq!(site.hunger, origin().situation().hunger);
        let after = self.plan(&goal, view(&self.mood(400), &options));
        assert_eq!(after.assessments()[0].result, Err(Exclusion::Invalidated));
        assert_eq!(after.proposal().unwrap().itinerary.routes, [6]);
        assert_eq!(after.event().due, 1000);
        let arrival = self.resolve(&after, 1);
        let Outcome::Continue(service) = self.apply(&after, arrival, facts(&after)) else {
            panic!()
        };
        assert_eq!(service.proposal(), after.proposal());
        assert_eq!(service.event().due, 1180);
        self.service(&service);
        println!(
            "door width={} spent=300 hunger=8000+17 site=3 next=11 authorized=1180 funds=10 paused=equal",
            self.1
        );
    }

    fn service(&self, plan: &Plan) {
        let grant = self.resolve(plan, 2);
        let mut ok = facts(plan);
        ok.map = map(&[]);
        let Outcome::Authorized(permit) = self.apply(plan, grant, ok) else {
            panic!()
        };
        assert_eq!(permit.proposal(), plan.proposal().unwrap());
        assert_eq!(permit.resolution(), grant);
        assert_eq!(permit.goal().situation().funds, 10);
        assert_eq!(permit.goal().history().len(), 3);
        let mut lost = ok;
        lost.observed.as_mut().unwrap().reservation = None;
        review(self.apply(plan, grant, lost), Review::Reservation);
        let mut price = ok;
        price.observed.as_mut().unwrap().offer.price = 3;
        review(self.apply(plan, grant, price), Review::Terms);
        let mut hours = ok;
        hours.observed.as_mut().unwrap().offer.closes = 1179;
        review(self.apply(plan, grant, hours), Review::Terms);
        let mut stop = ok;
        stop.interrupted = true;
        review(self.apply(plan, grant, stop), Review::Interrupted);
        let mut foreign = grant;
        foreign.event.id = 999;
        assert_eq!(
            plan.execute(self.0, foreign, ok, self.1),
            Err(SocietyError::Transport(Error::Shape))
        );
    }

    fn changed_path(&self, r: &Reaction) {
        let trip = self.plan(&origin(), view(r, &[far()]));
        let grant = self.resolve(&trip, 0);
        let mut broken = facts(&trip);
        broken.map = map(&PATHS[..3]);
        let stopped = review(self.apply(&trip, grant, broken), Review::Route);
        assert_eq!(
            (stopped.situation().place, stopped.situation().at),
            (4, 820)
        );
        assert_eq!(stopped.history()[0].spent, 720);
        let ask = Alternative {
            method: Method::Ask,
            closes: 1500,
            ..shop(25, 4, 0, 30)
        };
        let next = self.plan(&stopped, view(&self.mood(820), &[far(), ask]));
        assert_eq!(next.assessments()[0].result, Err(Exclusion::Invalidated));
        assert_eq!(next.stage(), Stage::Service);
        assert_eq!(next.event().due, 850);
        assert!(next.proposal().unwrap().itinerary.routes.is_empty());
    }

    fn funds(&self, r: &Reaction) {
        let mut offer = far();
        offer.closes = 5000;
        let trip = self.plan(&origin(), view(r, &[offer]));
        let grant = self.resolve(&trip, 0);
        let mut broke = facts(&trip);
        broke.funds = 0;
        let goal = review(self.apply(&trip, grant, broke), Review::Funds);
        assert_eq!(goal.situation().funds, 0);
        let wait = self.plan(&goal, view(&self.mood(820), &[offer]));
        assert_eq!(wait.stage(), Stage::Wait);
        assert_eq!(wait.assessments()[0].result, Err(Exclusion::Funds));
        let wake = Evidence {
            observed: None,
            funds: 2,
            ..broke
        };
        let updated = review(self.apply(&wait, self.resolve(&wait, 1), wake), Review::Due);
        let next = self.plan(
            &updated,
            View {
                review_at: 3000,
                ..view(&self.mood(2000), &[offer])
            },
        );
        assert_eq!((next.stage(), next.event().due), (Stage::Service, 2180));
    }

    fn one_way(&self, r: &Reaction) {
        let returning = Goal::new(Situation {
            place: 2,
            ..origin().situation()
        });
        let back = [shop(41, 1, 1, 60)];
        let full = self.plan(&returning, view(r, &back));
        assert_eq!(full.event().due, 190);
        let mut one_way = view(r, &back);
        one_way.map = map(&PATHS[..5]);
        let through = [far()];
        let outbound = self.plan(
            &origin(),
            View {
                alternatives: &through,
                ..one_way
            },
        );
        assert_eq!(outbound.event().due, 820);
        let missing = self.plan(&returning, one_way);
        assert_eq!(missing.assessments()[0].result, Err(Exclusion::NoRoute));
        assert_eq!((missing.stage(), missing.event().due), (Stage::Wait, 2000));
        println!(
            "network width={} outward=720 return=missing wake=2000 last_site=4 local_end=850 balance=0/2",
            self.1
        );
    }

    fn limits(&self, r: &Reaction) {
        let a = far();
        let test = |view: View<'_>, why| {
            assert_eq!(
                origin().plan(self.0, view, self.1),
                Err(SocietyError::Refused(why))
            )
        };
        test(view(r, &[a, a]), Refusal::Duplicate);
        test(view(r, &[a; 17]), Refusal::Capacity);
        let wrong = Reaction {
            at: 99,
            ..r.clone()
        };
        test(view(&wrong, &[]), Refusal::Time);
        let overflow = Alternative {
            service: u32::MAX,
            ..a
        };
        test(view(r, &[overflow]), Refusal::Range);
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let run = Run(&gpu, width);
        let r = run.mood(100);
        run.closing(&r);
        run.private(&r);
        run.door(&r);
        run.changed_path(&r);
        run.funds(&r);
        run.one_way(&r);
        run.limits(&r);
    }
}
