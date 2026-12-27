//! Real-device regression for villages with explicit quotas and poor homes.
//! Usage: check_quotas /path/to/hc-guard /path/to/reviewed [reference file].
use hermeneutic_core::{
    Error, Gpu, Output,
    village::{Density, Plan, Quotas, Village},
};
#[path = "support/projection.rs"]
#[allow(dead_code)]
mod projection;
use projection::{digest, state};

/// Results of the former engine. `scripts/eval/village-quotas.ts` rewrites them.
const REFERENCE: &str = include_str!("../../../eval/native/village-quotas.txt");
/// Batch and continuation limits of the public library.
const BATCH: usize = 64;
const RESUMED: usize = 32;

struct Case {
    line: usize,
    plan: Plan,
    /// Digests of the historical projection and of the remaining public fields.
    /// Empty when the former engine refused the recipe.
    want: Vec<String>,
}

fn plan(words: &[u32]) -> Plan {
    let density = [
        Density::Quiet,
        Density::Routine,
        Density::Fair,
        Density::Crisis,
    ];
    let key = [words[2], words[3]];
    let base = Plan::new(words[0], density[words[1] as usize], key, words[4]);
    if words[5] == 0 {
        return base;
    }
    let quotas = Quotas {
        households: std::array::from_fn(|i| words[5 + i]),
        ages: std::array::from_fn(|i| words[9 + i]),
        jobs: std::array::from_fn(|i| words[13 + i]),
        names: words[16],
        resources: std::array::from_fn(|i| words[17 + i]),
        business: std::array::from_fn(|i| words[21 + i]),
    };
    base.with(quotas).unwrap()
}

fn parse((index, text): (usize, &str)) -> Case {
    let (left, right) = text.split_once(" = ").unwrap();
    let words: Vec<_> = left.split(' ').map(|v| v.parse().unwrap()).collect();
    assert_eq!(words.len(), 24, "line {}", index + 1);
    let digests = right.split(' ').filter(|v| v.len() == 64);
    Case {
        line: index + 1,
        plan: plan(&words),
        want: digests.map(str::to_owned).collect(),
    }
}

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
    let cases = text.lines().enumerate().map(parse);
    let (valid, refused): (Vec<_>, Vec<_>) = cases.partition(|c| !c.want.is_empty());
    let mut resumed = 0;
    for (part, block) in valid.chunks(BATCH).zip([64, 128, 256].into_iter().cycle()) {
        resumed += verify(&g, part, block);
    }
    for case in &refused {
        let result = g.villages(&[case.plan], 64);
        assert_eq!(result.unwrap_err(), Error::Worker, "line {}", case.line);
    }
    println!(
        "{} villages, {resumed} continuations and {} refusals verified",
        valid.len(),
        refused.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_the_reference_file_when_parsing_then_one_batch_holds_every_accepted_row() {
        let cases: Vec<_> = REFERENCE.lines().enumerate().map(parse).collect();
        let digests = |count| cases.iter().filter(|c| c.want.len() == count).count();
        assert_eq!([digests(0), digests(2)], [12, BATCH]);
        assert_eq!(cases.len(), 12 + BATCH);
    }
}
