//! Private resident program. Only handles from this context and the
//! exact reviewed builds are accepted. All share the primary stream.
use super::*;
use crate::device::{image::Image, link};
use hermeneutic_schema::{batch::Mode, program};

impl Kernel<'_, '_> {
    pub(super) fn prepare_program(
        &mut self,
        permit: &mut impl FnMut() -> bool,
    ) -> Result<(), Fault> {
        if !self.session.job.program() {
            return Ok(());
        }
        for &m in self.session.job.modules() {
            let img = Image::embedded_for(m.image()).map_err(|_| Fault::at(Stage::Load, -1))?;
            if !permit() {
                return Err(Fault::at(Stage::Permit, -1));
            }
            link::free(self.session)?;
            self.load_one(m, img)?
        }
        Ok(())
    }
    fn load_one(&mut self, m: Mode, img: Image) -> Result<(), Fault> {
        let job = self.session.job;
        let inner = crate::device::probe::Batch::new(m, job.count(), job.block())
            .map_err(|_| Fault::at(Stage::Protocol, -1))?;
        let saved = self.session.park(Job::Batch(inner));
        let attempt = self
            .session
            .load(img)
            .map_err(|e| Fault::at(Stage::Load, e))
            .and_then(|()| link::check(self.session))
            .and_then(|_| {
                self.parameters()
                    .map_err(|e| Fault::at(Stage::Parameters, e))
            });
        self.session.restore(saved);
        attempt
    }
    pub(super) fn control(&self, job: Job, rows: &mut [u32]) -> Result<(), i32> {
        if !job.program() || job != self.session.job || rows.len() != job.count() as usize {
            return Err(-1);
        }
        self.data.check(job.size())?;
        for (i, dst) in rows.iter_mut().enumerate() {
            let at = 4 * (i * Mode::Play.stride() + Mode::Play.header());
            let src = self.data.address.checked_add(at as u64).ok_or(-1)?;
            // SAFETY: a completed event precedes this read. The carrier is a
            // verified resident program, the status word is in the i-th row, and the
            // exclusive output lives until the synchronous copy completes.
            ok(unsafe { (self.calls.download)(ptr::from_mut(dst).cast(), src, 4) })?
        }
        Ok(())
    }
    pub(super) fn choose(&mut self, phase: Option<(Mode, u32)>) -> Result<(), i32> {
        let job = self.session.job;
        if !job.program() {
            return Err(-1);
        }
        if let Some((m, token)) = phase {
            let mask = (token >> 8) & 255;
            if program::encode(job.count(), mask) != Some(token) || !job.modules().contains(&m) {
                return Err(-1);
            }
        }
        self.phase = phase;
        Ok(())
    }
    pub(super) fn arguments(&self, job: Job) -> Result<(Raw, u32), i32> {
        if let Some((mode, token)) = self.phase {
            if !job.program() {
                return Err(-1);
            }
            let member = self
                .session
                .members
                .iter()
                .find(|m| m.job.entry() == mode.entry())
                .ok_or(-1)?;
            populated(member.function)?;
            Ok((member.function, token))
        } else {
            populated(self.session.function)?;
            Ok((self.session.function, job.count()))
        }
    }
}
