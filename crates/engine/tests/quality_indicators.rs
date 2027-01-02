//! The extra consumer output is available only on a separate explicit run.
#[path = "../examples/check_quality/indicators.rs"]
mod indicators;

use indicators::{Indicators, requested};

#[test]
fn given_no_option_when_qualifying_then_the_normal_output_remains_the_default() {
    assert_eq!(requested(std::iter::empty()), Some(false));
    assert_eq!(requested(["--indicators".into()].into_iter()), Some(true));
    assert_eq!(requested(["--periods".into()].into_iter()), None);
    assert_eq!(
        requested(["--indicators".into(), "--indicators".into()].into_iter()),
        None
    );
}

#[test]
fn given_signed_readings_when_appending_then_keep_the_order_and_width() {
    let mut data = Indicators::new(128);
    data.add("trust", "control", &[-100, 0, 500]);
    data.add("service", "material", &[300, 1920]);
    assert_eq!(
        data.rows,
        [
            "indicator,128,trust,control,-100,0,500",
            "indicator,128,service,material,300,1920"
        ]
    );
}
