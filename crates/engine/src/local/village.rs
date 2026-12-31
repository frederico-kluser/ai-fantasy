//! The local transports share plans, checkpoints, replay and continuation.
use super::LocalGpu;
use crate::village::{Plan, Village, VillageBatch, replay};
use crate::{Error, Mode};
use std::io::Read;

impl LocalGpu {
    /// Generate up to 64 independent villages for 0 to 365 completed days.
    /// Use one cooperative block of 64, 128 or 256 threads per village.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use hermeneutic_core::{Error, LocalGpu, village::{Density, Plan}};
    /// # fn run() -> Result<(), Error> {
    /// let gpu = LocalGpu::open("target/debug/hc-guard", "kernels/probe/reviewed")?;
    /// let plan = Plan::new(300, Density::Crisis, [773300, 7703], 181);
    /// let batch = gpu.villages(&[plan], 128)?;
    /// let village = batch.village(0).ok_or(Error::Reply)?;
    /// let mut saved = Vec::new();
    /// village.save(&mut saved).map_err(|_| Error::Archive)?;
    /// let restored = gpu.reopen(saved.as_slice(), 64)?;
    /// let prior = restored.village(0).ok_or(Error::Reply)?;
    /// let year = gpu.advance(&[(prior, 365)], 256)?;
    /// println!("Living residents: {}", year.village(0).ok_or(Error::Reply)?.living());
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Empty or oversized batches, invalid quotas, unavailable hardware and
    /// incomplete results fail the whole request.
    pub fn villages(&self, plans: &[Plan], block: u32) -> Result<VillageBatch, Error> {
        #[cfg(target_os = "linux")]
        let frame = self.gpu.villages(plans, block)?.into_bytes();
        #[cfg(target_os = "macos")]
        let frame = {
            let input = crate::runner::village_input(&crate::village::inputs(plans)?, block)?;
            super::metal::villages(&self.worker, Mode::Village, &input, block)
                .map_err(super::metal_error)?
        };
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            VillageBatch::checked(Mode::Village, plans.len(), frame)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Err(Error::Worker)
    }

    /// Replay one HCV1 checkpoint on the local GPU.
    ///
    /// # Errors
    /// Rejects malformed storage, unavailable hardware and any state mismatch.
    pub fn reopen(&self, from: impl Read, block: u32) -> Result<VillageBatch, Error> {
        self.reopen_villages(&mut [from], block)
    }

    /// Replay 1 to 64 HCV1 checkpoints. Verify every byte before exposing any state.
    ///
    /// # Errors
    /// Rejects unsupported geometry before reading. A malformed checkpoint,
    /// replay mismatch or failed GPU operation invalidates the complete batch.
    pub fn reopen_villages(
        &self,
        readers: &mut [impl Read],
        block: u32,
    ) -> Result<VillageBatch, Error> {
        replay(
            readers,
            block,
            |plans, width| self.villages(plans, width),
            VillageBatch::village,
        )
    }

    /// Continue 1 to 32 verified villages through an absolute day in the same year.
    ///
    /// # Errors
    /// Rejects rewinds, no progress, targets beyond 365 days, invalid geometry,
    /// unavailable hardware or an incomplete response.
    pub fn advance(&self, plans: &[(Village<'_>, u32)], block: u32) -> Result<VillageBatch, Error> {
        #[cfg(target_os = "linux")]
        let frame = self.gpu.advance(plans, block)?.into_bytes();
        #[cfg(target_os = "macos")]
        let frame = {
            let input = crate::runner::advance_input(&crate::village::advancing(plans)?, block)?;
            super::metal::villages(&self.worker, Mode::Advance, &input, block)
                .map_err(super::metal_error)?
        };
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            VillageBatch::checked(Mode::Advance, plans.len(), frame)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Err(Error::Worker)
    }
}
