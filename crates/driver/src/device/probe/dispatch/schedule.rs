//! Read a device-selected queue. Control words carry only entry IDs.
//! The host groups identical requests. It cannot supply arbitrary code,
//! remap IDs, reorder a scene or resolve any social condition.
use hermeneutic_schema::{
    batch::{DONE, Mode},
    program::{self, PROGRAM},
};
pub(super) struct Schedule {
    count: u32,
    active: [u32; PROGRAM.len()],
}
impl Schedule {
    pub(super) fn read(ids: &[u32]) -> Result<Self, i32> {
        if ids.is_empty() || ids.len() > Mode::Play.limit() as usize {
            return Err(-1);
        }
        let mut active = [0; PROGRAM.len()];
        for (i, id) in ids.iter().enumerate() {
            if *id == DONE {
                continue;
            }
            let slot = PROGRAM.iter().position(|&m| m as u32 == *id).ok_or(-1)?;
            active[slot] |= 1 << i
        }
        Ok(Self {
            count: ids.len() as u32,
            active,
        })
    }
    pub(super) fn launches(&self) -> impl Iterator<Item = (Mode, u32)> {
        PROGRAM
            .into_iter()
            .zip(self.active)
            .filter_map(|(mode, mask)| Some((mode, program::encode(self.count, mask)?)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_two_programs_when_their_devices_request_different_phases_then_each_uses_its_own_mask()
    {
        let modes = [
            Mode::Verdict as u32,
            Mode::Voice as u32,
            DONE,
            Mode::Verdict as u32,
        ];
        let plan = Schedule::read(&modes).unwrap();
        assert_eq!(
            plan.launches().collect::<Vec<_>>(),
            vec![(Mode::Verdict, 0x8000_0904), (Mode::Voice, 0x8000_0204)]
        );
    }
    #[test]
    fn given_a_foreign_device_request_when_dispatching_then_no_code_can_be_loaded() {
        assert!(Schedule::read(&[Mode::Village as u32]).is_err());
        assert!(Schedule::read(&[Mode::Play as u32]).is_err());
        assert!(Schedule::read(&[0]).is_err());
        assert!(Schedule::read(&[u32::MAX]).is_err());
        assert!(Schedule::read(&[DONE; 9]).is_err());
        assert!(Schedule::read(&[]).is_err());
    }
    #[test]
    fn given_a_completed_program_when_all_rows_confirm_then_only_readback_remains() {
        assert_eq!(Schedule::read(&[DONE; 8]).unwrap().launches().next(), None);
    }
}
