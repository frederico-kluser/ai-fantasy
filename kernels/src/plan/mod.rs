//! MEN-06. A plan can use only privately learned methods. Ranking
//! consumes the admitted evidence and utilities from MEN-03 and MEN-04.
mod execution;
mod fingerprint;
mod methods;
mod stock;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use execution::Run;
use methods::Owner;
use stock::Stock;
const EMPTY: u32 = i32::MIN as u32;
fn excluded(stop: u32, reason: u32, exhausted: bool) -> u32 {
    if reason != 0 || stop == 6 {
        return reason;
    }
    if stop == 0 {
        return if exhausted { 104 } else { 0 };
    }
    stop + 100
}
fn rank(c: &mut Call) -> Check {
    let rows = c.table(5)?;
    let exhausted = (0..rows.n).any(|i| rows.at(i, 3) == 4);
    let mut best = [[0, 0, EMPTY]; 2];
    let mut refused = [[0; 2]; 50];
    let mut n = 0;
    for i in 0..rows.n {
        let [src, id, reason, stop, value] = core::array::from_fn(|j| rows.at(i, j as u32));
        require(matches!(src, 0 | 3 | 4) && stop <= 11, Fault::Invalid)?;
        require(
            !(0..i).any(|j| src == rows.at(j, 0) && id == rows.at(j, 1)),
            Fault::Duplicate,
        )?;
        let why = excluded(stop, reason, exhausted);
        if why == 0 {
            require(value != EMPTY, Fault::Denied)?;
            let entry = &mut best[usize::from(stop != 6)];
            if value as i32 > entry[2] as i32 {
                *entry = [src, id, value]
            }
        } else if src == 0 {
            insert_refusal(&mut refused[..=n], id, why);
            n += 1;
        }
    }
    publish_rank(c, best, &refused[..n])
}
fn insert_refusal(rows: &mut [[u32; 2]], id: u32, why: u32) {
    let mut j = rows.len() - 1;
    while j > 0 && rows[j - 1][0] > id {
        rows[j] = rows[j - 1];
        j -= 1;
    }
    rows[j] = [id, why];
}
fn publish_rank(c: &mut Call, best: [[u32; 3]; 2], refused: &[[u32; 2]]) -> Check {
    let [base, forecast] = best;
    require(base[2] != EMPTY, Fault::Denied)?;
    c.emit(base)?;
    c.emit(if forecast[2] as i32 > base[2] as i32 {
        forecast
    } else {
        base
    })?;
    c.put(refused.len() as u32)?;
    for &pair in refused {
        c.emit(pair)?
    }
    Ok(())
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Routes => methods::run(c),
        Rule::Rank => rank(c),
        Rule::Execute => execution::execute(c),
        _ => Err(Fault::Unknown),
    }
}
