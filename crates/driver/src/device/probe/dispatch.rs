//! One bounded transfer, two ordered events and a single outstanding operation.
//! A failed launch may leave a previous event pending. Drain before release.

use super::{Job, Progress, command::DEADLINE_US};
use crate::capacity::{GIB, MIB};
use crate::device::link::{Fault, Stage};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Output {
    pub bytes: Vec<u8>,
    pub progress: Progress,
}

#[derive(Clone, Copy)]
pub(crate) enum Event {
    Start,
    End,
}

pub(crate) trait Engine {
    fn parameters(&mut self) -> Result<(), i32>;
    fn available(&mut self) -> Result<u64, i32>;
    fn allocate(&mut self, size: usize) -> Result<(), i32>;
    fn upload(&mut self, bytes: &[u8]) -> Result<(), i32>;
    fn event(&mut self, event: Event) -> Result<(), i32>;
    fn now_us(&self) -> u64;
    fn record(&mut self, event: Event) -> Result<(), i32>;
    fn submit(&mut self, job: Job) -> Result<(), i32>;
    fn wait(&mut self) -> Result<(), i32>;
    fn elapsed(&mut self) -> Result<u64, i32>;
    fn download(&mut self, bytes: &mut [u8]) -> Result<(), i32>;
    fn drain(&mut self) -> i32;
    fn close(&mut self, event: Event) -> i32;
    fn release(&mut self) -> i32;
}

struct Transfer<'a, E: Engine> {
    engine: &'a mut E,
    allocated: bool,
    events: u8,
    pending: bool,
    progress: Progress,
}

fn at(step: Stage) -> impl FnOnce(i32) -> Fault {
    move |code| Fault::at(step, code)
}

impl<E: Engine> Transfer<'_, E> {
    fn execute(&mut self, job: Job, data: &mut [u8]) -> Result<(), Fault> {
        self.progress.free = self.engine.available().map_err(at(Stage::Memory))?;
        if self.progress.free < 2 * GIB + 16 * MIB {
            return Err(Fault::at(Stage::Memory, -1));
        }
        self.engine
            .allocate(data.len())
            .map_err(at(Stage::Allocate))?;
        self.allocated = true;
        self.engine.upload(data).map_err(at(Stage::Upload))?;
        self.engine
            .event(Event::Start)
            .map_err(at(Stage::StartEvent))?;
        self.events = 1;
        self.engine.event(Event::End).map_err(at(Stage::EndEvent))?;
        self.events = 2;
        self.invoke(job)?;
        self.engine.download(data).map_err(at(Stage::Download))
    }

    fn invoke(&mut self, job: Job) -> Result<(), Fault> {
        let start = self.engine.now_us();
        self.engine.record(Event::Start).map_err(at(Stage::Start))?;
        self.pending = true;
        self.engine.submit(job).map_err(at(Stage::Submit))?;
        self.progress.submitted = true;
        self.engine.record(Event::End).map_err(at(Stage::End))?;
        let waited = self.engine.wait();
        self.progress.wall_us = self.engine.now_us().checked_sub(start).unwrap_or(u64::MAX);
        waited.map_err(at(Stage::Wait))?;
        self.pending = false;
        self.progress.confirmed = true;
        self.progress.gpu_ns = self.engine.elapsed().map_err(at(Stage::Timing))?;
        if self.progress.wall_us > DEADLINE_US || self.progress.gpu_ns > DEADLINE_US * 1000 {
            return Err(Fault::at(Stage::Deadline, -1));
        }
        Ok(())
    }

    fn release(&mut self) {
        if !self.allocated {
            return;
        }
        self.allocated = false;
        let result = &mut self.progress.release;
        if self.pending {
            result[0] = self.engine.drain();
            if result[0] != 0 {
                // No proof of quiescence. Invalidate the whole owning context.
                result[1..].fill(-2);
                return;
            }
        }
        if self.events == 2 {
            result[1] = self.engine.close(Event::End);
        }
        if self.events >= 1 {
            result[2] = self.engine.close(Event::Start);
        }
        result[3] = self.engine.release();
    }
}

impl<E: Engine> Drop for Transfer<'_, E> {
    fn drop(&mut self) {
        self.release();
    }
}

fn checked(progress: Progress, result: Result<(), Fault>) -> Result<(), Fault> {
    result.map_err(|fault| Fault { progress, ..fault })?;
    let order = [
        Stage::Drain,
        Stage::CloseEnd,
        Stage::CloseStart,
        Stage::Free,
    ];
    for (step, code) in order.into_iter().zip(progress.release) {
        if code != 0 {
            return Err(Fault {
                progress,
                ..Fault::at(step, code)
            });
        }
    }
    Ok(())
}

pub(crate) fn run(
    engine: &mut impl Engine,
    job: Job,
    permit: impl FnOnce() -> bool,
) -> Result<Output, Fault> {
    let mut bytes = job.input();
    if bytes.is_empty() {
        return Ok(Output::default());
    }
    engine.parameters().map_err(at(Stage::Parameters))?;
    if !permit() {
        return Err(Fault::at(Stage::Permit, -1));
    }
    let mut transfer = Transfer {
        engine,
        allocated: false,
        events: 0,
        pending: false,
        progress: Progress::default(),
    };
    let result = transfer.execute(job, &mut bytes);
    transfer.release();
    let progress = transfer.progress;
    checked(progress, result)?;
    Ok(Output { bytes, progress })
}
