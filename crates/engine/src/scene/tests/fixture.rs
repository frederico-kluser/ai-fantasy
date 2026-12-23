use super::*;
#[path = "../../../examples/support/scene.rs"]
mod story;

pub(super) use story::{recipe, script};
pub(super) fn vector(index: usize) -> (Vec<u32>, Vec<u32>) {
    let raw = include_str!("../../../../../eval/native/play.txt");
    let line = raw
        .lines()
        .filter(|line| line.starts_with("140 "))
        .nth(index)
        .unwrap();
    let (q, res) = line.split_once("=>").unwrap();
    (words(q), words(res))
}
pub(super) fn words(s: &str) -> Vec<u32> {
    s.split_whitespace()
        .map(|w| w.parse::<i64>().unwrap() as u32)
        .collect()
}
