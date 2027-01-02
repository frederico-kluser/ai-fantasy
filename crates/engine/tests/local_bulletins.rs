//! No caller selects the speaker or listener.
use hermeneutic_core::{
    LocalGpu,
    bulletins::{Circuit, Error, RepairNotice, Window},
    households::{Day, Market},
    society::Program,
};

type Open = fn(&LocalGpu, &Market, &Day, u32) -> Result<Circuit, Error>;
type Repair = fn(&LocalGpu, &Market, &Day, &[RepairNotice], u32) -> Result<Circuit, Error>;

#[test]
fn given_a_commercial_day_when_opening_then_bind_the_actual_schedule_and_receipts() {
    let _: Open = Circuit::market;
    let _: Repair = Circuit::repair;
    let _: fn(&Circuit, &LocalGpu, Window, u32) -> Result<Circuit, Error> = Circuit::step;
    assert_eq!(Program::Bulletins as u32, 25);
}
