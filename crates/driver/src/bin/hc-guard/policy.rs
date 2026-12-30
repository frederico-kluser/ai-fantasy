//! Device policy is chosen by the command, never by a batch or an environment
//! variable. The worker and supervisor both check the selected policy.

use hermeneutic_driver::{
    device::{Error, LocalId, Profile, Ready, probe::Job},
    telemetry,
};
use std::io::Read;

pub(super) const IDLE_CHILD: &str = "--idle-child";
#[cfg(target_os = "linux")]
pub(super) const LOCAL_CHILD: &str = "--local-batch-child";

#[derive(Clone, Copy)]
pub(super) enum Policy {
    Reference,
    #[cfg(target_os = "linux")]
    Local,
}

impl Policy {
    pub(super) fn select(self) -> Result<LocalId, Error> {
        match self {
            Self::Reference => telemetry::select(None),
            #[cfg(target_os = "linux")]
            Self::Local => telemetry::select_local(),
        }
    }

    pub(super) fn prepare(self, attempt: u64, id: LocalId) -> Result<Ready, Error> {
        match self {
            Self::Reference => Ready::prepare(attempt, id),
            #[cfg(target_os = "linux")]
            Self::Local => Ready::prepare_local(attempt, id),
        }
    }

    pub(super) fn receive(self, pipe: impl Read) -> Result<Profile, Error> {
        match self {
            Self::Reference => Profile::receive(pipe),
            #[cfg(target_os = "linux")]
            Self::Local => Profile::receive_local(pipe),
        }
    }

    fn check(self, job: Job) -> Result<(), Error> {
        match (self, job) {
            (Self::Reference, _) => Ok(()),
            #[cfg(target_os = "linux")]
            (Self::Local, Job::Batch(_)) => Ok(()),
            #[cfg(target_os = "linux")]
            (Self::Local, _) => Err(Error::Protocol),
        }
    }

    pub(super) fn worker(self, job: Job, armed: bool) -> Result<&'static str, Error> {
        self.check(job)?;
        match (self, armed) {
            (Self::Reference, _) => Ok(IDLE_CHILD),
            #[cfg(target_os = "linux")]
            (Self::Local, true) => Ok(LOCAL_CHILD),
            #[cfg(target_os = "linux")]
            (Self::Local, false) => Err(Error::Protocol),
        }
    }

    pub(super) fn read_job(self, pipe: impl Read) -> Result<Job, Error> {
        let job = Job::receive(pipe).map_err(|_| Error::Protocol)?;
        self.check(job)?;
        Ok(job)
    }
}
