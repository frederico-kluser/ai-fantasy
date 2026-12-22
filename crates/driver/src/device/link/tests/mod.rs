//! Deterministic error sequences. No real CUDA or system binaries.

use super::*;

struct Fake {
    steps: Vec<Stage>,
    fail: Option<Stage>,
    cleanup: [i32; 3],
    missing: i32,
    binary: i32,
    free: u64,
}

impl Default for Fake {
    fn default() -> Self {
        Self {
            steps: vec![],
            fail: None,
            cleanup: [0; 3],
            missing: 500,
            binary: 89,
            free: 6 * GIB,
        }
    }
}

impl Fake {
    fn mark(&mut self, step: Stage) -> Result<(), i32> {
        self.steps.push(step);
        if self.fail == Some(step) {
            return Err(999);
        }
        Ok(())
    }
}

impl Link for Fake {
    fn create(&mut self) -> Result<(), i32> {
        self.mark(Stage::Create)
    }
    fn free(&mut self) -> Result<u64, i32> {
        self.mark(Stage::Memory)?;
        Ok(self.free)
    }
    fn load(&mut self, _: Image) -> Result<(), i32> {
        self.mark(Stage::Load)
    }
    fn find(&mut self) -> Result<(), i32> {
        self.mark(Stage::Entry)
    }
    fn binary(&mut self) -> Result<i32, i32> {
        self.mark(Stage::Binary)?;
        Ok(self.binary)
    }
    fn absent(&mut self) -> i32 {
        self.steps.push(Stage::Missing);
        self.missing
    }
    fn unload(&mut self) -> i32 {
        self.steps.push(Stage::Unload);
        self.cleanup[0]
    }
    fn destroy(&mut self) -> i32 {
        self.steps.push(Stage::Destroy);
        self.cleanup[1]
    }
    fn inactive(&mut self) -> i32 {
        self.steps.push(Stage::Idle);
        self.cleanup[2]
    }
}

fn attempt(host: &mut Fake) -> Result<Receipt, Fault> {
    qualify(host, Image::embedded().unwrap())
}

#[test]
fn given_a_reviewed_image_when_loading_then_module_dies_before_its_context() {
    use Stage::*;
    let mut fake = Fake::default();
    let receipt = attempt(&mut fake).unwrap();

    assert_eq!(receipt.context_free, 6 * GIB);
    assert_eq!(receipt.module_free, 6 * GIB);
    assert_eq!(
        fake.steps,
        [
            Create, Memory, Load, Entry, Binary, Missing, Memory, Unload, Destroy, Idle
        ]
    );
}

#[test]
fn given_a_failed_context_when_returning_then_there_is_no_handle_to_destroy() {
    let mut fake = Fake {
        fail: Some(Stage::Create),
        ..Fake::default()
    };
    let failure = attempt(&mut fake).unwrap_err();

    assert_eq!(failure.step, Stage::Create);
    assert_eq!(fake.steps, [Stage::Create]);
}

#[test]
fn given_a_failed_jit_when_returning_then_the_context_is_destroyed() {
    let mut fake = Fake {
        fail: Some(Stage::Load),
        ..Fake::default()
    };
    let failure = attempt(&mut fake).unwrap_err();

    assert_eq!(failure.step, Stage::Load);
    assert_eq!(failure.code, 999);
    assert_eq!(
        fake.steps,
        [
            Stage::Create,
            Stage::Memory,
            Stage::Load,
            Stage::Destroy,
            Stage::Idle
        ]
    );
}

#[test]
fn given_missing_symbols_when_linking_then_the_error_and_both_cleanups_survive() {
    let mut fake = Fake {
        fail: Some(Stage::Entry),
        cleanup: [1, 2, 3],
        ..Fake::default()
    };
    let failure = attempt(&mut fake).unwrap_err();

    assert_eq!(failure.step, Stage::Entry);
    assert_eq!(failure.cleanup, [1, 2, 3]);
}

#[test]
fn given_a_wrong_binary_when_querying_then_release_does_not_turn_failure_into_success() {
    let mut fake = Fake {
        binary: 80,
        ..Fake::default()
    };
    let failure = attempt(&mut fake).unwrap_err();

    assert_eq!(failure.step, Stage::Binary);
    assert!(
        fake.steps
            .ends_with(&[Stage::Unload, Stage::Destroy, Stage::Idle])
    );
}

#[test]
fn given_an_unexpected_export_when_looking_up_the_negative_control_then_the_load_fails() {
    let mut fake = Fake {
        missing: 0,
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Missing);
}

#[test]
fn given_an_unrelated_cuda_fault_when_looking_up_a_missing_symbol_then_it_cannot_pass() {
    let mut fake = Fake {
        missing: 999,
        ..Fake::default()
    };
    let fault = attempt(&mut fake).unwrap_err();
    assert_eq!(fault.step, Stage::Missing);
    assert_eq!(fault.code, 999);
}

#[test]
fn given_low_free_memory_after_context_creation_when_checking_then_no_module_is_loaded() {
    let mut fake = Fake {
        free: 2 * GIB,
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Memory);
    assert!(!fake.steps.contains(&Stage::Load));
}

#[test]
fn given_an_unload_failure_when_closing_then_destroy_is_still_attempted() {
    let mut fake = Fake {
        cleanup: [8, 0, 0],
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Unload);
    assert!(fake.steps.ends_with(&[Stage::Destroy, Stage::Idle]));
}

#[test]
fn given_a_destroy_failure_when_closing_then_success_is_impossible() {
    let mut fake = Fake {
        cleanup: [0, 8, 0],
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Destroy);
}

#[test]
fn given_a_current_context_after_destroy_when_closing_then_leak_detection_blocks() {
    let mut fake = Fake {
        cleanup: [0, 0, -1],
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Idle);
}

#[test]
fn given_the_success_frame_when_piped_then_measurements_survive_without_pointers() {
    let result = attempt(&mut Fake::default());
    let mut data = Vec::new();
    Receipt::send(result, &mut data).unwrap();
    assert_eq!(Receipt::receive(data.as_slice()), result);
}

#[test]
fn given_a_module_error_when_piped_then_releases_and_the_first_failure_survive() {
    let mut fake = Fake {
        fail: Some(Stage::Load),
        cleanup: [0, 919, -1],
        ..Fake::default()
    };
    let result = attempt(&mut fake);
    let mut data = Vec::new();
    Receipt::send(result, &mut data).unwrap();

    assert_eq!(Receipt::receive(data.as_slice()), result);
}

#[test]
fn given_a_partial_read_when_decoding_then_no_success_can_be_reported() {
    assert_eq!(
        Receipt::receive([0_u8; 1].as_slice()).unwrap_err().step,
        Stage::Protocol
    );
}

#[test]
fn given_an_invalid_tag_when_decoding_then_the_host_ignores_the_contents() {
    assert_eq!(
        Receipt::receive([255_u8; 128].as_slice()).unwrap_err().step,
        Stage::Protocol
    );
}

#[test]
fn given_a_zeroed_reply_when_decoding_then_zero_is_not_confirmation() {
    assert_eq!(
        Receipt::receive([0_u8; 128].as_slice()).unwrap_err().step,
        Stage::Protocol
    );
}
