//! Frozen wire fixtures. Device choices are never evaluated by these tests.
use super::*;
use crate::world_map::Scenario;

fn goal() -> Goal {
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

fn grant(plan: &Plan) -> Resolution {
    Resolution {
        event: plan.event(),
        granted: true,
        draw: 12,
    }
}

#[test]
fn given_new_funds_when_wait_ends_then_retain_the_confirmed_balance() {
    let goal = goal();
    let plan = Plan {
        event: goal.event(Stage::Wait, 2000, 0),
        goal,
        stage: Stage::Wait,
        proposal: None,
        assessments: vec![],
        path: vec![],
    };
    let response = plan
        .confirm(grant(&plan), &[1, 1, 1, 1900, 2, 0, 0, 18])
        .unwrap();
    let Outcome::Replan(updated) = response else {
        panic!()
    };
    assert_eq!(updated.situation().funds, 18);
}

fn map() -> WorldMap<'static> {
    let scenario = Scenario {
        population: 9,
        crisis: false,
    };
    WorldMap::import(
        &[1, 2],
        &[],
        &[Route {
            id: 8,
            from: 1,
            to: 2,
            seconds: 300,
        }],
        scenario,
    )
    .unwrap()
}

const OFFER: Alternative = Alternative {
    id: 12,
    revision: 3,
    method: Method::Buy,
    place: 2,
    opens: 0,
    closes: 700,
    service: 120,
    price: 8,
    benefit: 7000,
    commitment: 0,
    effort: 0,
    risk: 0,
    known_method: true,
    known_means: true,
    access: true,
    reservation: Some(41),
};

const CALM: Reaction = Reaction {
    resident: 7,
    at: 100,
    levels: [0; 10],
    stable: 0,
    trend: 0,
    effective: 0,
    qualifying: 0,
    goal: 0,
    tone: 0,
    causes: vec![],
};

fn view() -> View<'static> {
    static REACTION: Reaction = CALM;
    View {
        map: map(),
        map_revision: 1,
        alternatives: &[OFFER],
        reaction: &REACTION,
        review_at: 2000,
    }
}

fn routes() -> [Option<Itinerary>; 1] {
    [Some(Itinerary {
        from: 1,
        to: 2,
        departure: 100,
        arrival: 400,
        routes: vec![8],
    })]
}

const BOOKED: [u32; 13] = [0, 1, 1, 1, 400, 0, 12, 0, 520, 420, 800, 0, 5780];
const ARRIVED: [u32; 8] = [1, 0, 2, 300, 2, 520, 12, 10];
const DONE: [u32; 8] = [1, 0, 2, 120, 3, 0, 0, 10];
const DOOR: [u32; 8] = [1, 5, 2, 300, 2, 0, 0, 10];
const REPLY: SocietyError = SocietyError::Reply;
const BAD: SocietyError = SocietyError::Transport(Error::Shape);

fn chosen() -> Plan {
    goal().selected(view(), &routes(), &BOOKED).unwrap()
}

fn arrived() -> Plan {
    let p = chosen();
    let Outcome::Continue(plan) = p.confirm(grant(&p), &ARRIVED).unwrap() else {
        panic!()
    };
    plan
}

fn facts() -> Evidence<'static> {
    let hold = Reservation {
        id: 41,
        actor: 7,
        offer: 12,
        until: 520,
    };
    let observed = Observed {
        offer: OFFER,
        access: true,
        available: true,
        reservation: Some(hold),
    };
    Evidence {
        map: map(),
        funds: 10,
        observed: Some(observed),
        interrupted: false,
    }
}

fn offline() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/missing-worker", root).unwrap()
}

#[test]
fn given_known_terms_when_packed_then_bind_timing_and_private_reaction() {
    let request = goal().choices(view(), &routes());
    assert_eq!(
        request,
        [
            0, 7, 11, 1, 100, 1, 8000, 17, 10, 2000, 1, 7, 100, 0, 1, 0, 12, 1, 2, 3, 0, 700, 120,
            8, 7000, 0, 0, 0, 7, 41, 400, 1,
        ]
    );
}

#[test]
fn given_a_quote_when_selected_then_build_the_exact_arrival_event() {
    let p = chosen();
    assert_eq!(p.stage(), Stage::Travel);
    assert_eq!(p.event().id, 0x0b_0000_0001);
    assert_eq!(p.event().due, 400);
    let q = p.proposal().unwrap();
    assert_eq!(q.quote.utility, 5780);
    assert_eq!(q.itinerary.routes, [8]);
    assert_eq!(q.quote, p.assessments()[0].result.unwrap());
}

#[test]
fn given_a_route_when_executing_then_bind_expected_and_observed_segments() {
    let p = chosen();
    let input = p.check(grant(&p), facts()).unwrap();
    assert_eq!(
        input,
        [
            1, 7, 11, 1, 100, 1, 1, 400, 1, 12, 3, 2, 8, 520, 41, 12, 3, 8, 1, 1, 0, 10, 41, 7, 12,
            520, 1, 1, 0, 700, 120, 0, 700, 120, 2, 8, 1, 2, 300, 0, 8, 1, 2, 300, 0,
        ]
    );
}

#[test]
fn given_a_service_when_executing_then_retain_terms_without_repeating_the_trip() {
    let p = arrived();
    assert_eq!(p.stage(), Stage::Service);
    assert_eq!(p.proposal(), chosen().proposal());
    assert_eq!(p.check(grant(&p), facts()).unwrap()[26], 0);
    assert_eq!((p.event().phase, p.event().resource), (4, 12));
    let Outcome::Authorized(permit) = p.confirm(grant(&p), &DONE).unwrap() else {
        panic!()
    };
    assert_eq!(permit.resolution(), grant(&p));
    assert_eq!(permit.goal().history().len(), 2);
    assert_eq!(permit.proposal().offer, OFFER);
    assert_eq!(permit.goal().situation().hunger, goal().situation().hunger);
}

#[test]
fn given_a_closed_door_when_replanning_then_include_the_failed_revision() {
    let p = chosen();
    let Outcome::Replan(g) = p.confirm(grant(&p), &DOOR).unwrap() else {
        panic!()
    };
    assert_eq!((g.situation().place, g.situation().at), (2, 400));
    assert_eq!(g.history()[0].review, Some(Review::Door));
    let words = g.choices(view(), &[None]);
    assert_eq!(words[32..], [12, 3, 1, 5]);
    assert_eq!(words[30..32], [0, 0]);
}

#[test]
fn given_an_empty_path_when_read_then_accept_local_service() {
    let offer = Alternative { place: 1, ..OFFER };
    let route = Some(Itinerary {
        from: 1,
        to: 1,
        departure: 100,
        arrival: 100,
        routes: vec![],
    });
    let row = [0, 1, 2, 1, 220, 12, 12, 0, 220, 120, 800, 0, 6080];
    let plan = goal()
        .selected(
            View {
                alternatives: &[offer],
                ..view()
            },
            &[route],
            &row,
        )
        .unwrap();
    assert_eq!(plan.stage(), Stage::Service);
    assert_eq!(plan.event().resource, 12);
}

#[test]
fn given_an_excluded_offer_when_read_then_preserve_the_reason_and_wait() {
    let excluded = |reason| {
        let row = [0, 0, 0, 1, 2000, 0, 12, reason, 0, 0, 0, 0, 0];
        goal()
            .selected(view(), &[None], &row)
            .unwrap()
            .assessments()[0]
            .result
    };
    assert_eq!(excluded(1), Err(Exclusion::Method));
    assert_eq!(excluded(2), Err(Exclusion::Means));
    assert_eq!(excluded(3), Err(Exclusion::Access));
    assert_eq!(excluded(4), Err(Exclusion::Invalidated));
    assert_eq!(excluded(5), Err(Exclusion::NoRoute));
    assert_eq!(excluded(6), Err(Exclusion::Funds));
    assert_eq!(excluded(7), Err(Exclusion::Satisfied));
    assert_eq!(excluded(8), Err(Exclusion::Closed));
}

#[test]
fn given_an_inconsistent_quote_when_decoding_then_reject_wrong_echoes_and_deadlines() {
    let bad = |i: usize, v| {
        let mut row = BOOKED;
        row[i] = v;
        goal().selected(view(), &routes(), &row)
    };
    assert_eq!(bad(0, 1), Err(REPLY));
    assert_eq!(bad(1, 2), Err(REPLY));
    assert_eq!(bad(2, 2), Err(REPLY));
    assert_eq!(bad(3, 4), Err(REPLY));
    assert_eq!(bad(4, 399), Err(REPLY));
    assert_eq!(bad(5, 1), Err(REPLY));
    assert_eq!(bad(6, 14), Err(REPLY));
    assert_eq!(bad(7, 30), Err(REPLY));
    assert_eq!(bad(8, 521), Err(REPLY));
    assert_eq!(bad(12, 0), Err(REPLY));
    assert_eq!(
        goal().selected(view(), &routes(), &BOOKED[..12]),
        Err(REPLY)
    );
}

#[test]
fn given_a_wait_when_decoding_then_check_the_deadline_and_exclusion() {
    let wait = [0, 0, 0, 1, 2000, 0, 12, 5, 0, 0, 0, 0, 0];
    let p = goal().selected(view(), &[None], &wait).unwrap();
    let evidence = Evidence {
        observed: None,
        ..facts()
    };
    assert_eq!(p.check(grant(&p), evidence).unwrap()[6], 0);
    let mut bad = wait;
    bad[4] = 1999;
    assert_eq!(goal().selected(view(), &[None], &bad), Err(REPLY));
    bad[7] = 10;
    assert_eq!(goal().selected(view(), &[None], &bad), Err(REPLY));
}

#[test]
fn given_a_changed_path_when_read_then_accept_only_recorded_stops() {
    let p = chosen();
    let row = [1, 2, 1, 300, 2, 0, 0, 10];
    let Outcome::Replan(stopped) = p.confirm(grant(&p), &row).unwrap() else {
        panic!()
    };
    assert_eq!(stopped.situation().place, 1);
    let mut forged = row;
    forged[2] = 9;
    assert_eq!(p.confirm(grant(&p), &forged), Err(REPLY));
}

#[test]
fn given_a_corrupt_result_when_confirming_then_do_not_issue_a_permit() {
    let p = arrived();
    let bad = |i: usize, v| {
        let mut row = DONE;
        row[i] = v;
        p.confirm(grant(&p), &row)
    };
    assert_eq!(bad(0, 2), Err(REPLY));
    assert_eq!(bad(1, 1), Err(REPLY));
    assert_eq!(bad(1, 4), Err(REPLY));
    assert_eq!(bad(1, 17), Err(REPLY));
    assert_eq!(bad(2, 1), Err(REPLY));
    assert_eq!(bad(3, 121), Err(REPLY));
    assert_eq!(bad(4, 19), Err(REPLY));
    assert_eq!(bad(5, 800), Err(REPLY));
    let denied = Resolution {
        granted: false,
        ..grant(&p)
    };
    assert_eq!(p.confirm(denied, &DONE), Err(REPLY));
}

#[test]
fn given_a_forged_hold_when_encoding_then_reject_the_sentinel() {
    let offer = Alternative {
        reservation: Some(0),
        ..OFFER
    };
    assert_eq!(
        goal().admit(View {
            alternatives: &[offer],
            ..view()
        }),
        Err(BAD)
    );
    let mut evidence = facts();
    evidence
        .observed
        .as_mut()
        .unwrap()
        .reservation
        .as_mut()
        .unwrap()
        .id = 0;
    let p = chosen();
    assert_eq!(p.check(grant(&p), evidence), Err(BAD));
}

#[test]
fn given_wrong_inputs_when_submitting_then_fail_before_a_real_dispatch() {
    let gpu = offline();
    let oversized = View {
        alternatives: &[OFFER; 17],
        ..view()
    };
    assert_eq!(
        goal().plan(&gpu, oversized, 64),
        Err(SocietyError::Refused(Refusal::Capacity))
    );
    assert_eq!(goal().plan(&gpu, view(), 1), Err(BAD));
    let p = chosen();
    assert_eq!(p.execute(&gpu, grant(&p), facts(), 1), Err(BAD));
    assert_eq!(p.execute(&gpu, grant(&arrived()), facts(), 64), Err(BAD));
    let missing = Evidence {
        observed: None,
        ..facts()
    };
    assert_eq!(p.execute(&gpu, grant(&p), missing, 64), Err(BAD));
}
