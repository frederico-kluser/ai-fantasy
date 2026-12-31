//! Record the entire verified HCQ6 response, including the refusal header.
use super::{Error, runtime::capacity::Trial};
use std::{ffi::OsStr, io::Write};

fn selected(flag: Option<&OsStr>) -> bool {
    flag == Some(OsStr::new("1"))
}

pub(super) fn enabled() -> bool {
    selected(std::env::var_os("HC_METAL_CAPACITY_TRACE").as_deref())
}

pub(super) fn report(
    trial: Trial,
    [_, case, width]: [u32; 3],
    bytes: &[u8],
    trace: bool,
    mut log: impl Write,
) -> Result<(), Error> {
    let report = trial.verify(bytes)?;
    writeln!(log, "{report}").map_err(|_| Error::Dispatch)?;
    if trace {
        frames(width, case, bytes, log).map_err(|_| Error::Dispatch)?;
    }
    Ok(())
}

fn frames(width: u32, case: u32, bytes: &[u8], mut log: impl Write) -> std::io::Result<()> {
    let mut line = Vec::with_capacity(2 * bytes.len() + 64);
    write!(line, "Metal capacity frames width={width} case={case} hex=")?;
    for byte in bytes {
        write!(line, "{byte:02x}")?;
    }
    line.push(b'\n');
    log.write_all(&line)
}

#[cfg(test)]
mod tests {
    use super::super::{Error, measured, runtime::capacity::Trial};
    use std::ffi::OsStr;

    mod fixture {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../memory/src/capacity/vectors.rs"
        ));
    }

    fn record(case: u32, width: u32, bytes: &[u8], enabled: bool) -> Result<String, Error> {
        let trial = Trial::new(case, width).unwrap();
        let mut log = Vec::new();
        super::report(trial, [6, case, width], bytes, enabled, &mut log)?;
        Ok(String::from_utf8(log).unwrap())
    }

    fn control() -> Vec<u8> {
        let mut bytes = vec![0; 12];
        for op in [1, 2] {
            let frame = fixture::reference(64, 63, 64, op).map(u32::to_le_bytes);
            bytes.extend_from_slice(frame.as_flattened());
        }
        bytes
    }

    fn decode(hex: &str) -> Vec<u8> {
        let (pairs, rest) = hex.as_bytes().as_chunks::<2>();
        assert!(rest.is_empty());
        pairs
            .iter()
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
            .collect()
    }

    #[test]
    fn given_the_capacity_option_when_tracing_then_only_job_six_gains_grants() {
        let option = super::selected(Some(OsStr::new("1")));
        let job = 6u32.to_le_bytes();
        assert!(measured(&job, false, option));
        assert!(!measured(&job, true, false));
        assert!(!measured(&5u32.to_le_bytes(), false, option));
        assert!(!measured(&13u32.to_le_bytes(), false, option));
        assert!(!super::selected(None));
        assert!(!super::selected(Some(OsStr::new("01"))));
    }

    #[test]
    fn given_a_page_refusal_when_recording_then_keep_the_twelve_header_bytes() {
        let header = [1u32, 512, 0].map(u32::to_le_bytes);
        let bytes = header.as_flattened();
        let plain = record(5, 256, bytes, false).unwrap();
        assert_eq!(plain.lines().count(), 1);
        let expected = "Metal capacity frames width=256 case=5 hex=010000000002000000000000\n";
        assert_eq!(record(5, 256, bytes, true).unwrap(), plain + expected);
    }

    #[test]
    fn given_both_passes_when_recording_then_preserve_the_header_and_frame_order() {
        let bytes = control();
        let log = record(1, 64, &bytes, true).unwrap();
        assert_eq!(log.lines().count(), 2);
        let frames = log.lines().nth(1).unwrap();
        let hex = frames
            .strip_prefix("Metal capacity frames width=64 case=1 hex=")
            .unwrap();
        assert_eq!(hex.len(), 2072);
        assert_eq!(decode(hex), bytes);
    }

    #[test]
    fn given_a_damaged_reply_when_tracing_then_never_publish_partial_bytes() {
        let trial = Trial::new(1, 64).unwrap();
        let mut log = Vec::new();
        let mut bytes = control();
        bytes[1035] ^= 1;
        let result = super::report(trial, [6, 1, 64], &bytes, true, &mut log);
        assert_eq!(result, Err(Error::Verification));
        assert!(log.is_empty());
    }
}
