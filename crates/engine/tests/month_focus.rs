//! A camera projection can never mask a different simulation output.
#[path = "../examples/check_society/focus.rs"]
mod focus;
use hermeneutic_core::package::Transaction;

fn exchange(job: u32, operation: u32, command: &'static str) -> Transaction<'static> {
    Transaction {
        job,
        operation,
        command,
        response: "",
        input: b"input",
        output: b"out!",
    }
}

fn reference() -> Vec<Transaction<'static>> {
    let mut v = vec![exchange(4, 20, "DAY"); 582];
    v[0] = exchange(14, 20, "");
    v[581] = exchange(14, 20, "DAY");
    v
}

fn observed() -> Vec<Transaction<'static>> {
    let mut rows = reference();
    rows.insert(106, exchange(14, 20, "LOCATE 0 1"));
    rows.insert(202, exchange(14, 20, "LOCATE 0 none"));
    rows.insert(298, exchange(14, 20, "LOCATE 0 42"));
    rows.insert(309, exchange(14, 1, "WAIT"));
    rows.insert(310, exchange(14, 20, "WAIT"));
    rows.insert(311, exchange(14, 20, "WAIT"));
    rows.insert(321, exchange(14, 20, "REPORT 1 19 16 arrived 1310400"));
    rows.insert(322, exchange(14, 20, "REPORT 1 19 16 arrived 1310400"));
    rows.insert(399, exchange(14, 20, "LOCATE 0 none"));
    rows
}

#[test]
fn given_four_camera_changes_when_only_presenting_then_the_month_matches() {
    assert!(focus::same(&reference(), &observed()));
}

#[test]
fn given_a_distant_decision_when_one_word_changes_then_the_month_differs() {
    let mut observed = observed();
    observed[562].output = b"out?";
    assert!(!focus::same(&reference(), &observed));
}

#[test]
fn given_an_extra_agenda_when_comparing_then_do_not_discard_it_as_a_camera_change() {
    let mut observed = observed();
    observed[175] = exchange(14, 1, "WAIT");
    assert!(!focus::same(&reference(), &observed));
}

#[test]
fn given_an_unexpected_presentation_when_comparing_then_check_the_order_of_the_moves() {
    let mut observed = observed();
    observed.swap(106, 202);
    assert!(!focus::same(&reference(), &observed));
}
