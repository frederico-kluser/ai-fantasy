//! Human-readable observed values. Formatting never grants acceptance.

use super::{REPORT_LINE, STEPS, initial};
use std::fmt::{self, Write};

struct Root<'a>(&'a [u32; 64]);

impl fmt::Display for Root<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let words = self.0;
        let root = words[10];
        let pages = words[24..48].as_chunks::<8>().0;
        let Some(page) = pages.get(root as usize) else {
            return write!(f, "root={root} invalid");
        };
        write!(
            f,
            "root={root} revision={} count={} data={:?} index={:?} shared={:?}",
            page[0],
            page[1],
            &page[2..6],
            &page[6..],
            &words[16..18]
        )
    }
}

fn line(text: &mut String, before: &[u32; 64], after: &[u32; 64]) -> fmt::Result {
    let command = [after[2], after[5], after[6], after[7]];
    write!(
        text,
        "event={} command={command:?} status={} before {} after {} ",
        after[9],
        after[8],
        Root(before),
        Root(after)
    )?;
    write!(
        text,
        "candidate={} dirty={} validated={} fault={} candidate_event={} ",
        after[11], after[12], after[13], after[14], after[15]
    )?;
    writeln!(
        text,
        "readers={:?} reader_events={:?} observed={:?}",
        &after[18..21],
        &after[21..24],
        &after[48..59]
    )
}

/// Format each command and its observed before/after values without addresses.
/// Returns `None` for a wrong frame count. Always call [`super::verify`] to
/// establish whether the transcript is valid.
#[must_use]
pub fn report(frames: &[[u32; 64]]) -> Option<String> {
    if frames.len() != STEPS {
        return None;
    }
    let start = initial(frames[0][4]);
    let mut before = &start;
    let mut text = String::with_capacity(REPORT_LINE * STEPS);
    for frame in frames {
        line(&mut text, before, frame).ok()?;
        before = frame;
    }
    text.pop();
    Some(text)
}
