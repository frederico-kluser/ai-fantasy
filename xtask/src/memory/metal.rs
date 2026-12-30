//! Compare the complete, bounded Metal diagnostic stream with the last
//! reviewed corpus. No input to this checker can grant a roadmap receipt.
use hermeneutic_memory::pressure::{Case, Reason, Report};
use std::fs::File;
use std::io::Read;

#[cfg(test)]
mod tests;

const PRIOR: &str = "docs/evaluation/2026-12-30-vrm-07-sim.txt";
const LIMIT: u64 = 512 * 1024;
const BAD: &str = "cronologia inválida do supervisor Metal";
type Check<T> = Result<T, String>;

fn read(path: &str) -> Check<String> {
    let mut data = String::new();
    File::open(path)
        .and_then(|f| f.take(LIMIT + 1).read_to_string(&mut data))
        .map_err(|_| "falha de leitura do diagnóstico Metal")?;
    if data.len() as u64 > LIMIT || !data.ends_with('\n') {
        return Err("diagnóstico Metal truncado ou grande demais".into());
    }
    Ok(data)
}

pub(super) fn audit(plain: &str, checked: &str) -> Check<String> {
    let prior = read(PRIOR)?;
    compare(&read(plain)?, &read(checked)?, reference(&prior)?)?;
    Ok("Metal M1 · 66 pipelines instrumentados · 192 eventos · 45 filas · 12 sessões de supervisão · comparação local, sem aceite\n".into())
}

fn reference(text: &str) -> Check<&str> {
    let start = text.find("Metal device=Apple M1 job=1 rows=1025 width=64\n");
    let end = text.find("Metal device=Apple M1 job=3 rows=4 width=64\n");
    let bad = "referência Metal de VRM-07 inválida";
    let rows = text.get(start.ok_or(bad)?..end.ok_or(bad)?).ok_or(bad)?;
    let events: Vec<_> = rows.lines().filter(|s| s.starts_with("event=")).collect();
    if rows.lines().count() != 330
        || events.len() != 192
        || events[..64] != events[64..128]
        || events[..64] != events[128..]
    {
        return Err(bad.into());
    }
    Ok(rows)
}

fn field<'a>(parts: &mut std::str::SplitWhitespace<'a>, prefix: &str) -> Check<&'a str> {
    parts
        .next()
        .and_then(|s| s.strip_prefix(prefix))
        .ok_or_else(|| BAD.into())
}

fn number<T: std::str::FromStr>(text: &str) -> Check<T> {
    text.parse().map_err(|_| BAD.into())
}

fn reason(case: Case) -> Option<Reason> {
    match case {
        Case::Control => None,
        Case::Vram => Some(Reason::Vram),
        Case::Frozen => Some(Reason::Frozen),
        Case::Ram => Some(Reason::Ram),
    }
}

// Only observations of elapsed time may differ. Reconstruct and verify
// each report including its time bounds before dropping those fields.
fn timing(line: &str) -> Check<Report> {
    let (prefix, payload) = line.split_once(" case=").ok_or(BAD)?;
    let mut parts = payload.split_whitespace();
    let case = Case::try_from(number::<u32>(parts.next().ok_or(BAD)?)?).map_err(|_| BAD)?;
    field(&mut parts, "reason=")?;
    let sent = number(field(&mut parts, "sent=")?)?;
    let confirmed = number(field(&mut parts, "confirmed=")?)?;
    field(&mut parts, "pending=")?;
    let report = Report {
        case,
        sent,
        confirmed,
        reason: reason(case),
        error: None,
        root: number(field(&mut parts, "root=")?)?,
        revision: number(field(&mut parts, "revision=")?)?,
        denied: number(field(&mut parts, "denied=")?)?,
        grant_us: number(field(&mut parts, "grant_us=")?)?,
        ack_us: Some(number(field(&mut parts, "ack_us=")?)?),
        max_us: number(field(&mut parts, "max_us=")?)?,
        stop_us: match field(&mut parts, "stop_us=")? {
            "-" => None,
            s => Some(number(s)?),
        },
        exit_us: Some(number(field(&mut parts, "exit_us=")?)?),
        killed: number(field(&mut parts, "killed=")?)?,
    };
    report.verify().map_err(|_| BAD)?;
    if report.exit_us > Some(10_000_000) || line != format!("{prefix} {report}") {
        return Err(BAD.into());
    }
    Ok(report)
}

fn normalized(line: &str) -> Check<&str> {
    if line.starts_with("Metal pressure ") {
        timing(line)?;
        return line
            .split_once(" grant_us=")
            .map(|(s, _)| s)
            .ok_or_else(|| BAD.into());
    }
    Ok(line)
}

fn marker(line: &str) -> Option<String> {
    let entry = if line.starts_with("Metal device=Apple M1 job=1 ") {
        "dispatch"
    } else if line.starts_with("Metal device=Apple M1 job=3 ") {
        "draws"
    } else if line.starts_with("Metal index ")
        || line.starts_with("Metal HCPR ")
        || line.starts_with("Metal device=Apple M1 job=6 ")
    {
        "memory"
    } else {
        return None;
    };
    let width = line.split_whitespace().find(|s| s.starts_with("width="))?;
    Some(format!(
        "Metal shader_validation=enabled entry=hc_{entry}_v1 {width}"
    ))
}

fn compare(plain: &str, checked: &str, prior: &str) -> Check<()> {
    let mut ordinary = plain.lines();
    let mut audit = checked.lines().filter(|s| !banner(s));
    let mut count = 0;
    for (i, line) in prior.lines().enumerate() {
        if let Some(tag) = marker(line) {
            if audit.next() != Some(tag.as_str()) {
                return Err(format!(
                    "instrumentação divergente na linha lógica {}",
                    i + 1
                ));
            }
            count += 1;
        }
        let expected = normalized(line)?;
        let a = ordinary.next().ok_or("diagnóstico comum incompleto")?;
        let b = audit.next().ok_or("diagnóstico instrumentado incompleto")?;
        if normalized(a)? != expected || normalized(b)? != expected {
            return Err(format!("divergência Metal na linha lógica {}", i + 1));
        }
    }
    if count != 66 || ordinary.next().is_some() || audit.next().is_some() {
        return Err("diagnóstico Metal incompleto ou com saída adicional".into());
    }
    Ok(())
}

fn banner(line: &str) -> bool {
    let Some(head) = line.strip_suffix("] Metal GPU Validation Enabled") else {
        return false;
    };
    let Some((time, pid)) = head.split_once(" hc-guard[") else {
        return false;
    };
    time.bytes()
        .all(|c| c.is_ascii_digit() || b" -:.".contains(&c))
        && pid.bytes().all(|c| c.is_ascii_digit() || c == b':')
}
