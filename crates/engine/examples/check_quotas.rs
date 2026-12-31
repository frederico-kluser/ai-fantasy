//! Real-device regression for villages with explicit quotas and poor homes.
//! Usage: check_quotas /path/to/hc-guard /path/to/reviewed [reference file].
use hermeneutic_core::{Error, village::Village};
#[cfg(not(target_os = "macos"))]
use hermeneutic_core::{Gpu, Output};
#[cfg(target_os = "macos")]
use hermeneutic_core::{LocalGpu as Gpu, village::VillageBatch as Output};

#[cfg(target_os = "macos")]
const REJECTED: Error = Error::Shape;
#[cfg(not(target_os = "macos"))]
const REJECTED: Error = Error::Worker;
#[path = "support/projection.rs"]
#[allow(dead_code)]
mod projection;
#[path = "support/quotas.rs"]
mod quotas;
use projection::{digest, state};
use quotas::{Case, REFERENCE, cases, plan};

/// Batch and continuation limits of the public library.
const BATCH: usize = 64;
const RESUMED: usize = 32;

/// Size, debt, title and opening cash of every home, then parents and credit.
fn terms(v: Village<'_>) -> Vec<u32> {
    let homes = (0..v.households()).filter_map(|i| v.household(i));
    let people = (0..v.population()).filter_map(|i| v.resident(i));
    let mut words: Vec<_> = homes
        .flat_map(|h| [h.members, h.debt, h.owner, h.initial_cash])
        .collect();
    words.extend(people.flat_map(|p| p.parents.map(|id| id.unwrap_or(u32::MAX))));
    words.extend(v.credit());
    words
}

fn save(v: Village<'_>) -> Vec<u8> {
    let mut bytes = Vec::new();
    v.save(&mut bytes).unwrap();
    bytes
}

/// Cut every village at an arbitrary day and require the same final bytes.
fn resume(g: &Gpu, cases: &[Case], direct: &Output, block: u32) -> usize {
    let long: Vec<_> = (0..cases.len())
        .filter(|&i| direct.village(i).unwrap().days() > 1)
        .collect();
    for part in long.chunks(RESUMED) {
        let cut = |&i: &usize| {
            let mut words = cases[i].plan.words();
            words[4] = 1 + (words[2] ^ words[3]) % (words[4] - 1);
            plan(&words)
        };
        let first = g
            .villages(&part.iter().map(cut).collect::<Vec<_>>(), block)
            .unwrap();
        let days = |i: usize| direct.village(i).unwrap().days();
        let next: Vec<_> = (0..part.len())
            .map(|k| (first.village(k).unwrap(), days(part[k])))
            .collect();
        let end = g.advance(&next, block).unwrap();
        for (k, &i) in part.iter().enumerate() {
            let same = save(end.village(k).unwrap()) == save(direct.village(i).unwrap());
            assert!(same, "continuation of line {}", cases[i].line);
        }
    }
    long.len()
}

fn verify(g: &Gpu, cases: &[Case], block: u32) -> usize {
    let plans: Vec<_> = cases.iter().map(|c| c.plan).collect();
    let direct = g.villages(&plans, block).unwrap();
    for (i, case) in cases.iter().enumerate() {
        let v = direct.village(i).unwrap();
        let mine = [digest(&state(v)), digest(&terms(v))];
        assert_eq!(mine[..], case.want[..], "line {}", case.line);
    }
    resume(g, cases, &direct, block)
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let g = Gpu::open(args.next().unwrap(), args.next().unwrap()).unwrap();
    let text = match args.next() {
        Some(file) => std::fs::read_to_string(file).unwrap(),
        None => REFERENCE.to_owned(),
    };
    let (valid, refused): (Vec<_>, Vec<_>) =
        cases(&text).into_iter().partition(|c| !c.want.is_empty());
    let mut resumed = 0;
    for (part, block) in valid.chunks(BATCH).zip([64, 128, 256].into_iter().cycle()) {
        resumed += verify(&g, part, block);
    }
    for case in &refused {
        let result = g.villages(&[case.plan], 64);
        assert_eq!(result.unwrap_err(), REJECTED, "line {}", case.line);
    }
    println!(
        "{} villages, {resumed} continuations and {} refusals verified",
        valid.len(),
        refused.len()
    );
}
