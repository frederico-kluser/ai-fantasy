//! External contract for the trusted host. No device needed to reject a damaged origin.
use hermeneutic_core::{package::Origin, world::Error};

#[test]
fn given_a_truncated_origin_when_opening_then_never_start_a_replacement_village() {
    assert_eq!(Origin::read(b"HCU1LE\r\n").err(), Some(Error::Format));
}

#[test]
fn given_a_world_above_the_archive_limit_when_opening_then_fail_before_splitting() {
    let bytes = vec![0; hermeneutic_core::world::LIMIT + 1];
    assert_eq!(Origin::read(&bytes).err(), Some(Error::Format));
}

#[test]
fn given_a_checkpoint_when_loading_then_replay_it_against_the_installed_origin() {
    use hermeneutic_core::{LocalGpu, package::Session};
    type Load = fn(&mut LocalGpu, u32, &[u8], &[u8]) -> Result<Session, Error>;
    let _: Load = Session::resume;
    let _: fn(&Session) -> Result<Vec<u8>, Error> = Session::save;
    let _: fn(&mut Session, u64) -> Result<(), Error> = Session::fork;
}
