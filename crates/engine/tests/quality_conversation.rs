//! The trusted coordinator cannot inject a customer, speaker or reputation.
use hermeneutic_core::{
    LocalGpu,
    bulletins::{Circuit, Window},
    households::Day,
    repair::{Error, Guild, quality::conversation::Assessment},
};

type Open = for<'a> fn(&'a Guild, &LocalGpu, &Day, u32) -> Result<Assessment<'a>, Error>;

#[test]
fn given_a_daily_delivery_when_sharing_then_bind_knowledge_to_the_original_coordinator() {
    let _: Open = Guild::conversation;
    let _: fn(&Guild, &Assessment<'_>) -> Result<Guild, Error> = Guild::with_assessment;
    let _: fn(&Guild) -> &[Circuit] = Guild::conversations;
    let _ = Assessment::circuit;
    let _ = Assessment::step;
    assert_eq!(Window::default().seconds, 5);
}
