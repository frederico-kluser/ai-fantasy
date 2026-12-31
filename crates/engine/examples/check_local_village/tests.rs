use super::proof::confirm;
use super::*;
#[test]
fn given_the_local_projection_when_hashing_then_the_reference_digest_is_portable() {
    assert_eq!(
        projection::digest(&[0]),
        "df3f619804a92fdb4057192dc43dd748ea778adc52bc498ce80524c014b81119"
    );
}

#[test]
fn given_the_frozen_corpus_when_selecting_the_crisis_then_both_cuts_share_the_plan() {
    assert_eq!(projection::cases(181)[15], profile(181));
    assert_eq!(projection::cases(365)[15], profile(365));
}

#[test]
fn given_a_missing_worker_when_starting_then_the_pilot_reports_the_failed_phase() {
    let args = ["/no-such-worker".into()];
    assert_eq!(check(args.into_iter()).unwrap_err(), "fundação (Worker)");
}

#[test]
fn given_extra_parameters_when_starting_then_no_directory_is_created() {
    let args = ["worker".into(), ".".into(), "extra".into()];
    assert_eq!(
        check(args.into_iter()).unwrap_err(),
        "argumentos excedentes"
    );
}

#[test]
fn given_a_checkpoint_when_bytes_change_then_report_the_first_difference() {
    assert_eq!(compare(&[1, 2, 3], &[1, 2, 3], 365), Ok(()));
    assert_eq!(
        compare(&[1, 2, 3], &[1, 4, 5], 365).unwrap_err(),
        "HCV1 divergente no byte 1 do dia 365"
    );
    assert_eq!(
        compare(&[1, 2, 3], &[1, 2], 181).unwrap_err(),
        "HCV1 divergente no byte 2 do dia 181"
    );
}

#[test]
fn given_an_annual_digest_when_matching_then_only_the_same_plan_and_horizon_pass() {
    let annual = "66b24a4f15ff1d8e0dba3608c3e63d71f6edc1138ac2a57aac38ae042c075858";
    assert_eq!(confirm(15, 365, annual), Ok(()));
    assert!(confirm(15, 181, annual).is_err());
    assert!(confirm(15, 120, annual).is_err());
    assert!(confirm(14, 365, annual).is_err());
    assert!(confirm(16, 365, annual).is_err());
}

#[test]
fn given_a_report_when_rendering_then_only_confirmed_numbers_are_shown() {
    let counts = [0, 0, 40, 0, 0, 0, 13, 0, 0, 0, 0, 0, 3, 7, 0, 0];
    let choice = Choice {
        actor: 9,
        contact: Some(14),
        kind: 2,
        initiated: true,
        met: Some(14),
    };
    let purchase = Purchase {
        event: 1,
        buyer: 8,
        household: 2,
        vendor: 4,
        cost: 6,
        score: 5,
    };
    let text = report(150, counts, [8, 3], choice, purchase);
    assert!(text.contains("dia 150. Mortes 3, despejos negados 7, empréstimos pagos 3 de 8"));
    assert!(text.contains("Com 40 presentes houve 13 encontros"));
    assert!(text.contains("o morador 14"));
    assert!(text.contains("lar 4 por 6 moedas do lar 2"));
}
