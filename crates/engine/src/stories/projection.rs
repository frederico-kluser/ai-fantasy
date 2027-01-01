//! Validate projected references and the public/private boundary before publication.
use super::wire::NEWS;
use super::*;
use Error::Reply as Invalid;

fn pair(words: &[u32]) -> u64 {
    u64::from(words[0]) | (u64::from(words[1]) << 32)
}

fn optional(word: u32) -> Option<u32> {
    (word != NONE).then_some(word)
}

fn kind(tag: u32) -> Checked<Kind> {
    match tag {
        1 => Ok(Kind::Debt),
        2 => Ok(Kind::Breach),
        3 => Ok(Kind::Refusal),
        4 => Ok(Kind::Contested),
        _ => Err(Invalid),
    }
}

fn masked(words: &[u32]) -> Checked<()> {
    if words.iter().any(|&v| v != NONE) {
        return Err(Invalid);
    }
    Ok(())
}

fn context(input: &[u32], r: &[u32]) -> Checked<Option<Employment>> {
    if r[5] == NONE {
        masked(&r[6..9])?;
        return Ok(None);
    }
    if r[5..8] != input[16..19] || (input[0] != NONE && r[8] != NONE) {
        return Err(Invalid);
    }
    let reference = [2, r[7], r[6], r[3], r[5], r[8]];
    let rows = &input[wire::HIRE..wire::HIRE + 7 * input[21] as usize];
    if !rows
        .as_chunks::<7>()
        .0
        .iter()
        .any(|f| reference == [f[0], f[1], f[3], f[4], f[5], f[6]])
    {
        return Err(Invalid);
    }
    Ok(Some(Employment {
        employer: r[5],
        place: r[6],
        hired_at: r[7],
        event: optional(r[8]),
    }))
}

fn lineage(w: &[u32], raw: &[u32], technical: bool) -> Checked<Option<Lineage>> {
    if !technical {
        masked(&raw[6..])?;
        return Ok(None);
    }
    if w[6..] != raw[6..] {
        return Err(Invalid);
    }
    let occurrence = pair(&raw[12..]);
    Ok(Some(Lineage {
        fact: pair(&raw[6..]),
        root: (raw[8], pair(&raw[9..])),
        previous: optional(raw[11]),
        occurrence: (occurrence != u64::MAX).then_some(occurrence),
    }))
}

fn claim(input: &[u32], r: &[u32]) -> Checked<Claim> {
    if !(1..=16).contains(&r[0]) || !(input[1]..=input[2]).contains(&r[1]) {
        return Err(Invalid);
    }
    let k = NEWS + 14 * (r[0] - 1) as usize;
    let w = &input[k..k + 14];
    if w[..6] != r[..6] || r[5] >= r[0] {
        return Err(Invalid);
    }
    let version = match r[4] {
        1 => Version::Kept,
        2 => Version::Missed,
        3 => Version::Explained,
        _ => return Err(Invalid),
    };
    Ok(Claim {
        receipt: r[0],
        at: r[1],
        speaker: optional(r[2]),
        source: optional(r[3]),
        version,
        target: (r[5] != 0).then_some(r[5]),
        diagnostics: lineage(w, r, input[0] == NONE)?,
    })
}

fn balance(w: &[u32], r: &[u32]) -> Checked<Evidence> {
    masked(&r[14..])?;
    let origin = if w[0] == NONE {
        if r[11] != w[23] || r[12..14] != w[9..11] {
            return Err(Invalid);
        }
        Some(Financing {
            collection: r[11],
            request: pair(&r[12..]),
        })
    } else {
        masked(&r[11..14])?;
        None
    };
    Ok(Evidence::Balance {
        remaining: r[9],
        due: r[10],
        origin,
    })
}

fn refusal(w: &[u32], r: &[u32]) -> Checked<Evidence> {
    masked(&r[10..12])?;
    masked(&r[28..])?;
    let reply = if w[0] == NONE {
        Some(pair(&r[12..]))
    } else {
        masked(&r[12..14])?;
        None
    };
    let cause = claim(w, &r[14..28])?;
    if cause.at != r[1] {
        return Err(Invalid);
    }
    Ok(Evidence::Refusal {
        cause,
        delta: r[9] as i32,
        reply,
    })
}

fn dispute(w: &[u32], r: &[u32]) -> Checked<Evidence> {
    masked(&r[9..14])?;
    let left = claim(w, &r[14..28])?;
    let right = claim(w, &r[28..])?;
    if (left.at, right.at) != (r[1], r[2]) {
        return Err(Invalid);
    }
    Ok(Evidence::Contested { left, right })
}

fn authorized(w: &[u32], r: &[u32], kind: Kind) -> Checked<()> {
    let financial = matches!(kind, Kind::Debt | Kind::Breach);
    let owner = if financial { w[5] } else { w[11] };
    if r[3] != w[4] || r[4] != owner {
        return Err(Invalid);
    }
    if w[0] != NONE && w[0] != owner && !(financial && w[0] == w[4]) {
        return Err(Invalid);
    }
    Ok(())
}

fn finding(w: &[u32], r: &[u32; SIZE]) -> Checked<Finding> {
    if r[1] > r[2] || !(w[1]..=w[2]).contains(&r[2]) {
        return Err(Invalid);
    }
    let kind = kind(r[0])?;
    authorized(w, r, kind)?;
    let evidence = match kind {
        Kind::Debt | Kind::Breach => balance(w, r)?,
        Kind::Refusal => refusal(w, r)?,
        Kind::Contested => dispute(w, r)?,
    };
    Ok(Finding {
        kind,
        from: r[1],
        through: r[2],
        subject: r[3],
        observer: r[4],
        context: context(w, r)?,
        evidence,
    })
}

pub(super) fn read(input: &[u32], out: &[u32]) -> Checked<Vec<Finding>> {
    let (rows, tail) = out.as_chunks::<SIZE>();
    if !tail.is_empty() || rows.len() > LIMIT {
        return Err(Invalid);
    }
    rows.iter().map(|r| finding(input, r)).collect()
}
