//! Compact numerical diagnostics. Never used as input to a simulation step.
use std::{ffi::OsString, fmt::Write};

pub(super) fn requested(mut args: impl Iterator<Item = OsString>) -> Option<bool> {
    match (args.next(), args.next()) {
        (None, None) => Some(false),
        (Some(key), None) if key == "--indicators" => Some(true),
        _ => None,
    }
}

pub(super) struct Indicators {
    width: u32,
    pub(super) rows: Vec<String>,
}

impl Indicators {
    pub(super) fn new(width: u32) -> Self {
        Self {
            width,
            rows: Vec::new(),
        }
    }
    pub(super) fn add(&mut self, kind: &str, branch: &str, values: &[i64]) {
        let mut row = format!("indicator,{},{kind},{branch}", self.width);
        for x in values {
            write!(row, ",{x}").unwrap();
        }
        self.rows.push(row);
    }
}
