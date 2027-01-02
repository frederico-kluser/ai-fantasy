//! One bounded ASCII line per command. Never execute an oversized suffix.
use std::io::{self, BufRead};

pub struct Options {
    pub width: u32,
    pub source: Option<&'static str>,
    pub fork: Option<u64>,
}

impl Options {
    pub fn parse(args: &[&str]) -> io::Result<Self> {
        let bad = || io::Error::from(io::ErrorKind::InvalidInput);
        let (width, mode) = match args {
            ["--width", n @ ("64" | "128" | "256"), rest @ ..] => {
                (n.parse().map_err(|_| bad())?, rest)
            }
            _ => (64, args),
        };
        let (source, fork) = match mode {
            [] => (None, None),
            ["--resume"] => (Some("save.hcu"), None),
            ["--continue"] => (Some("live.hcu"), None),
            ["--resume", "--fork", id] => {
                let key = id.parse::<u64>().map_err(|_| bad())?;
                if key == 0 || key.to_string() != *id {
                    return Err(bad());
                }
                (Some("save.hcu"), Some(key))
            }
            _ => return Err(bad()),
        };
        Ok(Self {
            width,
            source,
            fork,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Frame {
    End,
    Invalid,
    Line(String),
}

pub fn read(stream: &mut impl BufRead) -> io::Result<Frame> {
    let mut line = String::with_capacity(256);
    loop {
        let data = stream.fill_buf()?;
        if data.is_empty() {
            return Ok(if line.is_empty() {
                Frame::End
            } else {
                Frame::Invalid
            });
        }
        let byte = data[0];
        stream.consume(1);
        match byte {
            b'\n' if line.is_empty() => return Ok(Frame::Invalid),
            b'\n' => return Ok(Frame::Line(line)),
            32..=126 if line.len() < 256 => line.push(char::from(byte)),
            _ => {
                stream.skip_until(b'\n')?;
                return Ok(Frame::Invalid);
            }
        }
    }
}

pub fn slot(line: &str) -> Option<u8> {
    let value = line.strip_prefix("SAVE ")?;
    let n = value.parse::<u8>().ok()?;
    (n < 100 && n.to_string() == value).then_some(n)
}
