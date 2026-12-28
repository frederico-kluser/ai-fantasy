//! Recipes and results of the former engine, one per line.
//! `scripts/eval/village-quotas.ts` rewrites the stored file and draws new ones.
use hermeneutic_core::village::{Density, Plan, Quotas};

pub(super) const REFERENCE: &str = include_str!("../../../../eval/native/village-quotas.txt");

pub(super) struct Case {
    pub(super) line: usize,
    pub(super) plan: Plan,
    /// Digests of the historical projection and of the remaining public fields.
    /// Empty when the former engine refused the recipe.
    pub(super) want: Vec<String>,
}

/// The 24 words of a plan. A zero household count selects the preset.
pub(super) fn plan(words: &[u32]) -> Plan {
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

fn case((index, text): (usize, &str)) -> Case {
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

pub(super) fn cases(text: &str) -> Vec<Case> {
    text.lines().enumerate().map(case).collect()
}
