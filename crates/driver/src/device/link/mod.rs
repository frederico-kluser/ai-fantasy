//! Supervised loading and bounded qualification. Stage failures and cleanup failures
//! are independent. Only the owned worker creates a context.

#[cfg(test)]
mod tests;
mod wire;

use super::image::Image;
use super::probe::{Progress, Resource, dispatch::Output};
use crate::capacity::{GIB, MIB};

/// Stage at which the attempt failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Stage {
    /// Incomplete or impossible worker reply.
    Protocol = 1,
    /// Context creation failed.
    Create,
    /// Memory read or minimum remaining budget failed.
    Memory,
    /// The driver could not load the module.
    Load,
    /// The required function was unavailable.
    Entry,
    /// Function was compiled for another device.
    Binary,
    /// The absent-symbol control did not return CUDA_ERROR_NOT_FOUND.
    Missing,
    /// Unloading failed.
    Unload,
    /// Context release failed.
    Destroy,
    /// This process still has a current or primary context.
    Idle,
    /// Unexpected CUDA kernel parameter widths, offsets or count.
    Parameters,
    /// Missing fresh supervisor permission to allocate.
    Permit,
    /// Buffer creation failed.
    Allocate,
    /// Host-to-device copy failed.
    Upload,
    /// Start event creation failed.
    StartEvent,
    /// End event creation failed.
    EndEvent,
    /// Could not record the start.
    Start,
    /// The driver rejected the launch.
    Submit,
    /// Unable to enqueue completion.
    End,
    /// The event did not confirm completion.
    Wait,
    /// Elapsed time was unavailable or invalid.
    Timing,
    /// Device-to-host copy failed.
    Download,
    /// Fallback synchronization failed.
    Drain,
    /// Completion event release failed.
    CloseEnd,
    /// Start event release failed.
    CloseStart,
    /// Device buffer release failed.
    Free,
    /// The in-flight batch exceeded the qualification deadline.
    Deadline,
    /// The initial upload did not reach a confirmed synchronization point.
    Uploaded,
    /// A private execution stream could not be created.
    Stream,
    /// The private stream did not confirm completion.
    Finish,
    /// The caller requested a controlled synchronization failure.
    InjectedWait,
    /// Stream destruction failed.
    CloseStream,
    /// Controlled reservation, pressure or loss during the capacity trial.
    InjectedCapacity,
}

/// First failing stage plus the three independent release results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    /// First failed stage, even if release also failed.
    pub step: Stage,
    /// Numeric driver status or invalid observed value.
    pub code: i32,
    /// Unload, destroy, inactivity check. Zero means no error.
    pub cleanup: [i32; 3],
    /// Submission and cleanup facts from the nested diagnostic.
    pub progress: Progress,
}

impl Fault {
    pub(super) fn at(step: Stage, code: i32) -> Self {
        Self {
            step,
            code,
            cleanup: [0; 3],
            progress: Progress::default(),
        }
    }

    fn protocol() -> Self {
        Self::at(Stage::Protocol, -1)
    }
}

/// A result is returned only after the context is gone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Receipt {
    /// Free bytes measured in the new context.
    pub context_free: u64,
    /// Free bytes after loading and resolving the entry point.
    pub module_free: u64,
    /// Submission and confirmed completion for the bounded operation.
    pub progress: Progress,
    /// Raw readback awaiting independent comparison with the requested job.
    pub bytes: Vec<u8>,
}

pub(super) trait Link {
    fn create(&mut self) -> Result<(), i32>;
    fn free(&mut self) -> Result<u64, i32>;
    fn load(&mut self, image: Image) -> Result<(), i32>;
    fn find(&mut self) -> Result<(), i32>;
    fn binary(&mut self) -> Result<i32, i32>;
    fn absent(&mut self) -> i32;
    fn unload(&mut self) -> i32;
    fn destroy(&mut self) -> i32;
    fn inactive(&mut self) -> i32;
}

const MIN_FREE: u64 = 2 * GIB + 16 * MIB;
const EXPECTED: i32 = 89;
const NOT_FOUND: i32 = 500;

pub(super) fn free(api: &mut impl Link) -> Result<u64, Fault> {
    let bytes = api.free().map_err(|v| Fault::at(Stage::Memory, v))?;
    if bytes < MIN_FREE {
        return Err(Fault::at(Stage::Memory, -1));
    }
    Ok(bytes)
}

pub(super) fn check(api: &mut impl Link) -> Result<u64, Fault> {
    api.find().map_err(|v| Fault::at(Stage::Entry, v))?;
    let binary = api.binary().map_err(|v| Fault::at(Stage::Binary, v))?;
    if binary != EXPECTED {
        return Err(Fault::at(Stage::Binary, binary));
    }
    let missing = api.absent();
    if missing != NOT_FOUND {
        return Err(Fault::at(Stage::Missing, missing));
    }
    free(api)
}

struct Owner<'a, D: Link> {
    api: &'a mut D,
    module: bool,
    defer: bool,
    active: bool,
}

impl<D: Link> Owner<'_, D> {
    fn examine(&mut self, image: Image) -> Result<Receipt, Fault> {
        let context_free = free(self.api)?;
        self.api
            .load(image)
            .map_err(|v| Fault::at(Stage::Load, v))?;
        self.module = true;
        let module_free = check(self.api)?;
        Ok(Receipt {
            context_free,
            module_free,
            ..Receipt::default()
        })
    }

    fn perform(
        &mut self,
        image: Image,
        task: impl FnOnce(&mut D) -> Result<Output, Fault>,
    ) -> Result<Receipt, Fault> {
        let mut receipt = self.examine(image)?;
        let result = task(self.api);
        if result.as_ref().is_err_and(|e| e.progress.release[0] != 0) {
            // The driver could not prove quiescence. Destroy the entire
            // private context instead of racing a potentially live kernel.
            self.defer = true;
        }
        let output = result?;
        receipt.bytes = output.bytes;
        receipt.progress = output.progress;
        Ok(receipt)
    }

    fn release(&mut self) -> [i32; 3] {
        if !self.active {
            return [0; 3];
        }
        self.active = false;
        let unload = match (self.module, self.defer) {
            (false, _) => 0,
            (true, true) => -2,
            (true, false) => self.api.unload(),
        };
        [unload, self.api.destroy(), self.api.inactive()]
    }
}

impl<D: Link> Drop for Owner<'_, D> {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

pub(super) fn qualify<D: Link>(
    api: &mut D,
    image: Image,
    task: impl FnOnce(&mut D) -> Result<Output, Fault>,
) -> Result<Receipt, Fault> {
    api.create().map_err(|v| Fault::at(Stage::Create, v))?;
    let mut owner = Owner {
        api,
        module: false,
        defer: false,
        active: true,
    };
    let mut result = owner.perform(image, task);
    let cleanup = owner.release();
    let progress = match &mut result {
        Ok(positive) => &mut positive.progress,
        Err(error) => &mut error.progress,
    };
    progress.acquire(Resource::Context);
    if owner.module {
        progress.acquire(Resource::Module);
        progress.retire(Resource::Module, cleanup[0]);
    }
    progress.retire(Resource::Context, cleanup[1]);
    let receipt = result.map_err(|f| Fault { cleanup, ..f })?;
    for (step, code) in [Stage::Unload, Stage::Destroy, Stage::Idle]
        .into_iter()
        .zip(cleanup)
    {
        if code != 0 {
            return Err(Fault {
                step,
                code,
                cleanup,
                progress: receipt.progress,
            });
        }
    }
    Ok(receipt)
}
