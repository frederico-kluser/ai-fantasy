//! Hand the stdout pipe to the pressure monitor only after profile admission.
use super::{Failure, Handoff, Image, Job, Linux, Observation, Policy, Worker, mpsc};
use hermeneutic_driver::device::{link::Receipt, pressure, probe::Probe};
use hermeneutic_memory::pressure::{Case, Report};

impl Linux {
    pub(crate) fn arm_pressure(&mut self, image: Image, job: Job) -> Result<(), Failure> {
        if !matches!(self.policy, Policy::Reference)
            || Probe::publication(job.block()).map(Job::Memory) != Ok(job)
            || self.live.is_some()
        {
            return Err(Failure::Unexpected);
        }
        self.arm(image);
        self.job = job;
        let (sender, pipe) = mpsc::sync_channel(1);
        self.publication = Some(Handoff {
            sender: Some(sender),
            pipe,
        });
        Ok(())
    }

    pub(crate) fn watch(
        &mut self,
        case: Case,
        mut monitor: impl FnMut(Observation) -> bool,
    ) -> Result<(Report, Option<Receipt>), Failure> {
        let image = self.image.ok_or(Failure::Unexpected)?;
        let digest = image
            .digest()
            .as_bytes()
            .try_into()
            .map_err(|_| Failure::Unexpected)?;
        let mut owned = self.live.take().ok_or(Failure::Unexpected)?;
        let handoff = self.publication.take().ok_or(Failure::Unexpected)?;
        owned.child.stdout = Some(handoff.pipe.try_recv().map_err(|_| Failure::Unexpected)?);
        let worker = Worker::of(&owned.child, owned.attempt).for_context();
        let result =
            pressure::watch_with_receipt(&mut owned.child, digest, self.job.block(), case, || {
                let sample = self.reader.read(Some(worker));
                monitor(Observation {
                    now: self.reader.now_us(),
                    sample,
                })
            });
        owned.reaped = matches!(owned.child.try_wait(), Ok(Some(_)));
        self.next = 0;
        match result {
            Ok(pair) if owned.reaped => Ok(pair),
            Ok(_) => Err(Failure::Stop),
            Err(fault) => {
                eprintln!(
                    "Erro: supervisão interrompida ({:?}), {} — Solução: confira a telemetria e preserve a revisão confirmada",
                    fault.cause, fault.report
                );
                Err(Failure::Unexpected)
            }
        }
    }
}
