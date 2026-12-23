//! One fixed candidate row. A verified label is independent of its
//! score. Only the first eleven fields participate in equality.
use crate::{
    rules::{Check, Fault, List, NONE, require},
    utterance::{Label, Topic},
};

#[derive(Clone, Copy)]
pub(crate) struct Alternative {
    pub l: Label,
    pub answers: bool,
}
impl Alternative {
    #[inline(never)]
    pub fn read(t: List, i: u32) -> Check<Self> {
        let [
            act,
            tone,
            targets,
            kind,
            arg,
            intensity,
            volume,
            lie,
            object,
            cell,
            blamed,
            answers,
        ] = t.fields(i);
        require(act < 20 && tone < 6 && kind < 9 && volume < 3, Fault::Range)?;
        require(answers < 2 && lie < 2 && intensity <= 10000, Fault::Range)?;
        require(targets == NONE || targets < 256, Fault::Range)?;
        require(
            (blamed == NONE || blamed < 8) && (object == NONE || object < 9),
            Fault::Range,
        )?;
        let l = Label {
            act,
            tone,
            targets,
            topic: Topic { kind, arg },
            intensity,
            volume,
            lie: lie == 1,
            object,
            cell,
            blamed,
        };
        Ok(Self {
            l,
            answers: answers == 1,
        })
    }
}
