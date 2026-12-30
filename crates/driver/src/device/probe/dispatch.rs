//! One bounded transfer, two ordered events and a single outstanding operation.
//! A failed launch may leave a previous event pending. Drain before release.

mod memory;
mod schedule;
mod transfers;
use super::{Job, Progress, Resource, command::DEADLINE_US};
use crate::capacity::{GIB, MIB};
use crate::device::link::{Fault, Stage};
use hermeneutic_schema::batch::Mode;
pub(crate) use memory::{
    Slots,
    arenas::{Layout as ArenaLayout, Pages, arenas},
    capacity::{Capacity, capacity},
    measure,
    publication::{Publication, pressure, publication},
};
use schedule::Schedule;
pub(crate) use transfers::{Pinned, transfers};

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
    fn queue(&mut self, job: Job, rows: &mut [u32]) -> Result<(), i32>;
    fn select(&mut self, phase: Option<(Mode, u32)>) -> Result<(), i32>;
    fn parameters(&mut self) -> Result<(), i32>;
    fn available(&mut self) -> Result<u64, i32>;
    fn allocate(&mut self, size: usize) -> Result<(), i32>;
    fn upload(&mut self, bytes: &[u8]) -> Result<(), i32>;
    fn uploaded(&mut self) -> Result<(), i32>;
    fn stream(&mut self) -> Result<(), i32>;
    fn event(&mut self, event: Event) -> Result<(), i32>;
    fn now_us(&self) -> u64;
    fn record(&mut self, event: Event) -> Result<(), i32>;
    fn submit(&mut self, job: Job) -> Result<(), i32>;
    fn wait(&mut self) -> Result<(), i32>;
    fn finish(&mut self) -> Result<(), i32>;
    fn elapsed(&mut self) -> Result<u64, i32>;
    fn download(&mut self, bytes: &mut [u8]) -> Result<(), i32>;
    fn drain(&mut self) -> i32;
    fn close(&mut self, event: Event) -> i32;
    fn close_stream(&mut self) -> i32;
    fn release(&mut self) -> i32;
}

struct Transfer<'a, E: Engine> {
    engine: &'a mut E,
    released: bool,
    pending: bool,
    progress: Progress,
}

fn at(step: Stage) -> impl FnOnce(i32) -> Fault {
    move |code| Fault::at(step, code)
}

impl<'a, E: Engine> Transfer<'a, E> {
    fn new(engine: &'a mut E) -> Self {
        Self {
            engine,
            released: false,
            pending: false,
            progress: Progress::default(),
        }
    }

    /// Reserve and fill the primary buffer, then create the private queue.
    fn open(&mut self, data: &[u8]) -> Result<(), Fault> {
        self.allocate(data.len())?;
        self.initialize(data)
    }

    // Arena roots must bind the obtained page before the first upload.
    fn allocate(&mut self, bytes: usize) -> Result<(), Fault> {
        self.progress.free = self.engine.available().map_err(at(Stage::Memory))?;
        if self.progress.free < 2 * GIB + 16 * MIB {
            return Err(Fault::at(Stage::Memory, -1));
        }
        self.engine.allocate(bytes).map_err(at(Stage::Allocate))?;
        self.progress.acquire(Resource::Buffer);
        Ok(())
    }

    fn initialize(&mut self, data: &[u8]) -> Result<(), Fault> {
        // Pageable uploads may return before DMA finishes. Establish a
        // context-wide barrier before using the separate nonblocking stream.
        self.pending = true;
        self.engine.upload(data).map_err(at(Stage::Upload))?;
        self.engine.uploaded().map_err(at(Stage::Uploaded))?;
        self.pending = false;
        self.engine.stream().map_err(at(Stage::Stream))?;
        self.progress.acquire(Resource::Stream);
        self.engine
            .event(Event::Start)
            .map_err(at(Stage::StartEvent))?;
        self.progress.acquire(Resource::Start);
        self.engine.event(Event::End).map_err(at(Stage::EndEvent))?;
        self.progress.acquire(Resource::End);
        Ok(())
    }

    fn execute(&mut self, job: Job, data: &mut [u8]) -> Result<(), Fault> {
        self.open(data)?;
        if job.program() {
            self.sequence(job)?
        } else {
            self.invoke(job)?
        }
        self.engine.download(data).map_err(at(Stage::Download))
    }

    fn sequence(&mut self, job: Job) -> Result<(), Fault> {
        let mut queues = [0u32; Mode::Play.limit() as usize];
        let commands = &mut queues[..job.count() as usize];
        for _ in 0..hermeneutic_schema::program::ROUNDS {
            self.launch(job, None)?;
            commands.fill(0);
            self.engine
                .queue(job, commands)
                .map_err(at(Stage::Download))?;
            let todo = Schedule::read(commands, job.modules()).map_err(at(Stage::Protocol))?;
            let mut phases = todo.launches().peekable();
            if phases.peek().is_none() {
                return Ok(());
            }
            for phase in phases {
                self.launch(job, Some(phase))?
            }
        }
        Err(Fault::at(Stage::Deadline, -1))
    }
    fn launch(&mut self, job: Job, phase: Option<(Mode, u32)>) -> Result<(), Fault> {
        self.engine.select(phase).map_err(at(Stage::Entry))?;
        self.timed(job)
    }

    /// One launch of a sequence. Totals add up and the plain fields keep the peaks.
    fn timed(&mut self, job: Job) -> Result<(), Fault> {
        let previous = self.progress;
        self.progress.confirmed = false;
        self.invoke(job)?;
        // Each sample has already passed both 100 ms deadlines. The bounds
        // on dispatches give totals below 2^64 even on the slowest valid run.
        let p = &mut self.progress;
        p.program.launches += 1;
        p.program.gpu_ns += p.gpu_ns;
        p.program.wall_us += p.wall_us;
        p.gpu_ns = p.gpu_ns.max(previous.gpu_ns);
        p.wall_us = p.wall_us.max(previous.wall_us);
        Ok(())
    }

    fn invoke(&mut self, job: Job) -> Result<(), Fault> {
        let start = self.engine.now_us();
        self.pending = true;
        self.engine.record(Event::Start).map_err(at(Stage::Start))?;
        self.engine.submit(job).map_err(at(Stage::Submit))?;
        self.progress.submitted = true;
        self.engine.record(Event::End).map_err(at(Stage::End))?;
        let waited = self
            .engine
            .wait()
            .map_err(at(Stage::Wait))
            .and_then(|_| self.engine.finish().map_err(at(Stage::Finish)));
        self.progress.wall_us = self.engine.now_us().checked_sub(start).unwrap_or(u64::MAX);
        waited?;
        // Real driver faults take precedence. The synthetic status enters
        // the same abort path before timing, readback or confirmation.
        if job.inject_sync() {
            if self.progress.wall_us > DEADLINE_US {
                return Err(Fault::at(Stage::Deadline, -1));
            }
            return Err(Fault::at(Stage::InjectedWait, -8));
        }
        self.pending = false;
        self.progress.confirmed = true;
        self.progress.gpu_ns = self.engine.elapsed().map_err(at(Stage::Timing))?;
        if self.progress.wall_us > DEADLINE_US || self.progress.gpu_ns > DEADLINE_US * 1000 {
            return Err(Fault::at(Stage::Deadline, -1));
        }
        Ok(())
    }

    fn release(&mut self) {
        if self.released || !self.progress.has(Resource::Buffer) {
            return;
        }
        self.released = true;
        let p = &mut self.progress;
        if self.pending {
            p.fallback = true;
            p.release[0] = self.engine.drain();
            if p.release[0] != 0 {
                // No proof of quiescence. Invalidate the owning context.
                p.release[1..].fill(-2);
                return;
            }
        }
        if p.has(Resource::End) {
            p.release[1] = self.engine.close(Event::End);
            p.retire(Resource::End, p.release[1]);
        }
        if p.has(Resource::Start) {
            p.release[2] = self.engine.close(Event::Start);
            p.retire(Resource::Start, p.release[2]);
        }
        if p.has(Resource::Stream) {
            p.release[3] = self.engine.close_stream();
            p.retire(Resource::Stream, p.release[3]);
        }
        p.release[4] = self.engine.release();
        p.retire(Resource::Buffer, p.release[4]);
    }
}

impl<E: Engine> Drop for Transfer<'_, E> {
    fn drop(&mut self) {
        self.release();
    }
}

fn checked<T>(progress: Progress, result: Result<T, Fault>) -> Result<T, Fault> {
    let value = result.map_err(|fault| Fault { progress, ..fault })?;
    let order = [
        Stage::Drain,
        Stage::CloseEnd,
        Stage::CloseStart,
        Stage::CloseStream,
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
    Ok(value)
}

pub(crate) fn run(
    engine: &mut impl Engine,
    job: Job,
    permit: impl FnOnce() -> bool,
) -> Result<Output, Fault> {
    transfer(engine, job, job.input(), permit)
}

pub(crate) fn transfer(
    engine: &mut impl Engine,
    job: Job,
    mut bytes: Vec<u8>,
    permit: impl FnOnce() -> bool,
) -> Result<Output, Fault> {
    if bytes.len() != job.size() {
        return Err(Fault::at(Stage::Protocol, -1));
    }
    if bytes.is_empty() {
        return Ok(Output::default());
    }
    engine.parameters().map_err(at(Stage::Parameters))?;
    if !permit() {
        return Err(Fault::at(Stage::Permit, -1));
    }
    let mut transfer = Transfer::new(engine);
    let result = transfer.execute(job, &mut bytes);
    transfer.release();
    let progress = transfer.progress;
    checked(progress, result)?;
    Ok(Output { bytes, progress })
}
