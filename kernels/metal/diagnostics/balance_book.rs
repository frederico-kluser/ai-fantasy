//! Per-thread identity ledger for the disposable Metal worker. Keys never escape.
use std::collections::BTreeMap;
use std::fmt::Write;

type Check<T = ()> = Result<T, &'static str>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Pool,
    Device,
    Data,
    Library,
    Function,
    Pipeline,
    Queue,
    Retain,
    Bytes,
    Length,
    Command,
    Compute,
    Blit,
}
use Class::*;

const NAMES: [&str; 13] = [
    "pool", "device", "data", "library", "function", "pipeline", "queue", "retain", "bytes",
    "length", "command", "compute", "blit",
];

#[derive(Clone, Copy)]
pub enum Op {
    Take(Class),
    Release,
    Dispatch,
    Pop,
    Begin(Class, usize),
    End,
    Commit,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Encoding,
    Ready,
    Submitted,
    Complete,
}

#[derive(Default)]
pub struct Book {
    // Each live identity has a stack of +1 references. Only a queue can
    // be explicitly retained while another +1 still belongs to this worker.
    live: BTreeMap<usize, Vec<Class>>,
    pools: Vec<usize>,
    commands: BTreeMap<usize, Stage>,
    encoders: BTreeMap<usize, (Class, usize)>,
    totals: [[u64; 2]; NAMES.len()],
    submitted: u64,
    completed: u64,
    empty: u64,
    discarded: u64,
}

impl Book {
    fn take(&mut self, id: usize, class: Class) -> Check {
        if class == Retain {
            if self.live.get(&id).and_then(|s| s.first()) != Some(&Queue) {
                return Err("retain");
            }
        } else if self.live.contains_key(&id) || self.encoders.contains_key(&id) {
            return Err("duplicate");
        }
        match class {
            Pool => self.pools.push(id),
            Command => {
                self.commands.insert(id, Stage::Idle);
            }
            Compute | Blit => return Err("borrow"),
            _ => (),
        }
        self.live.entry(id).or_default().push(class);
        self.totals[class as usize][0] += 1;
        Ok(())
    }

    fn retire(stage: Option<Stage>, empty: &mut u64, discarded: &mut u64) -> Check {
        match stage.ok_or("command")? {
            Stage::Encoding => return Err("encoding"),
            Stage::Submitted => return Err("inflight"),
            Stage::Idle => *empty += 1,
            Stage::Ready => *discarded += 1,
            Stage::Complete => (),
        }
        Ok(())
    }

    fn release(&mut self, id: usize, op: Op) -> Check {
        let refs = self.live.get_mut(&id).ok_or("identity")?;
        let class = refs.pop().ok_or("identity")?;
        match (class, op) {
            (Pool, Op::Pop) if self.pools.pop() == Some(id) => (),
            (Pool, Op::Pop) => return Err("lifo"),
            (Data, Op::Dispatch) => (),
            (Pool | Data, _) => return Err("api"),
            (Command, Op::Release) => Self::retire(
                self.commands.remove(&id),
                &mut self.empty,
                &mut self.discarded,
            )?,
            (_, Op::Release) => (),
            _ => return Err("api"),
        }
        if refs.is_empty() {
            self.live.remove(&id);
        }
        self.totals[class as usize][1] += 1;
        Ok(())
    }

    fn transition(&mut self, id: usize, old: Stage, new: Stage, reason: &'static str) -> Check {
        let state = self.commands.get_mut(&id).ok_or("command")?;
        if *state != old {
            return Err(reason);
        }
        *state = new;
        Ok(())
    }

    fn begin(&mut self, id: usize, kind: Class, command: usize) -> Check {
        if !matches!(kind, Compute | Blit)
            || self.live.contains_key(&id)
            || self.encoders.contains_key(&id)
        {
            return Err("borrow");
        }
        self.transition(command, Stage::Idle, Stage::Encoding, "encoding")?;
        self.encoders.insert(id, (kind, command));
        self.totals[kind as usize][0] += 1;
        Ok(())
    }

    pub fn observe(&mut self, id: usize, op: Op) -> Check {
        if id == 0 {
            return Err("null");
        }
        match op {
            Op::Take(class) => self.take(id, class),
            Op::Release | Op::Dispatch | Op::Pop => self.release(id, op),
            Op::Begin(kind, command) => self.begin(id, kind, command),
            Op::End => {
                let (kind, command) = self.encoders.remove(&id).ok_or("encoder")?;
                self.transition(command, Stage::Encoding, Stage::Ready, "end")?;
                self.totals[kind as usize][1] += 1;
                Ok(())
            }
            Op::Commit => {
                self.transition(id, Stage::Ready, Stage::Submitted, "commit")?;
                self.submitted += 1;
                Ok(())
            }
            Op::Done => {
                self.transition(id, Stage::Submitted, Stage::Complete, "completion")?;
                self.completed += 1;
                Ok(())
            }
        }
    }

    pub fn summary(&self, held: bool) -> Check<String> {
        let mut text = String::new();
        let mut open = 0;
        for (i, [added, returned]) in self.totals.iter().copied().enumerate() {
            let outer = [Pool, Device, Pipeline, Bytes]
                .iter()
                .any(|k| *k as usize == i);
            if added != returned + u64::from(held && outer) {
                return Err(if held { "held" } else { "live" });
            }
            open += added - returned;
            write!(text, "{}={added}/{returned} ", NAMES[i]).map_err(|_| "format")?;
        }
        if !self.commands.is_empty()
            || !self.encoders.is_empty()
            || self.completed != self.submitted
            || self.live.len() as u64 != open
            || self.pools.len() != usize::from(held)
        {
            return Err("unfinished");
        }
        let Self {
            submitted,
            completed,
            empty,
            discarded,
            ..
        } = self;
        Ok(format!(
            "{text}submitted={submitted} completed={completed} empty={empty} discarded={discarded} open={open}"
        ))
    }
}
