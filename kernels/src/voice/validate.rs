//! Preserve the first diagnostic and the offending target. The raw
//! target list remains available until duplicate and order checks finish.
use crate::{
    acoustics::Voice,
    ray,
    rules::{Call, Check, Fault, List, NONE, require},
    scene::Scene,
    utterance::Label,
    verbs::ACTS,
};

type Problem = Option<[u32; 2]>;
fn problem(n: u32) -> Problem {
    Some([n, NONE])
}

fn fields(s: Scene, l: Label) -> Problem {
    if l.intensity > 10000 {
        return problem(0);
    }
    if l.blamed != NONE && !l.lie {
        return problem(1);
    }
    let need = matches!(l.act, 7 | 8);
    if need != (l.object != NONE) {
        return problem(if need { 2 } else { 3 });
    }
    if (l.act == 15) != (l.cell != NONE) {
        return problem(if l.act == 15 { 4 } else { 5 });
    }
    let g = s.now.stage.g;
    if l.cell != NONE && (l.cell >= g.n || g.kind(l.cell) >= 4) {
        return problem(6);
    }
    None
}
fn shape(l: Label, targets: List) -> Problem {
    let group = l.targets == NONE;
    match l.act {
        14 | 15 | 18 if group || targets.n > 0 => problem(7),
        16 | 17 | 19 if group => problem(8),
        16 | 17 if targets.n != 1 => problem(9),
        19 if targets.n == 0 => problem(10),
        _ => None,
    }
}
fn list(s: Scene, id: u32, targets: List) -> Problem {
    let at = |i| targets.at(i, 0);
    if (1..targets.n).any(|i| at(i) <= at(i - 1)) {
        return problem(11);
    }
    if (0..targets.n).any(|i| at(i) == id) {
        return Some([12, id]);
    }
    (0..targets.n)
        .map(at)
        .find(|&target| !s.here(target))
        .map(|v| [13, v])
}
fn reach(s: Scene, id: u32, l: Label) -> Problem {
    let g = s.now.stage.g;
    let source = s.actor(id).cell();
    let voice = Voice::new(l.volume, s.now.noise as u32);
    for target in s.ids().filter(|&k| l.specified(k)) {
        let dest = s.actor(target).cell();
        if l.act == 19 && ray::distance(g.width, source, dest) > 1 {
            return Some([15, target]);
        }
        if l.speech() && voice.earshot(g, source, dest) != 0 {
            return Some([14, target]);
        }
    }
    None
}
fn fact(s: Scene, id: u32, l: Label) -> Problem {
    let i = s.book.index(l.topic.arg);
    if i == NONE {
        return problem(17);
    }
    if l.topic.kind == 4 && s.book.facts.at(i, 4) == 0 {
        return problem(18);
    }
    if !matches!(l.act, 3 | 6) {
        return None;
    }
    let m = s.known(id, i);
    if !s.details(m) {
        return problem(19);
    }
    if l.act == 6 && l.targets != NONE {
        let innocent = l.targets & !s.offenders(m, i);
        if innocent != 0 {
            return Some([20, innocent.trailing_zeros()]);
        }
    }
    None
}
fn topic(s: Scene, id: u32, l: Label) -> Problem {
    let accepted = ACTS[l.act as usize][5];
    let t = l.topic;
    if accepted != 512 && accepted & (1 << t.kind) == 0 {
        return problem(16);
    }
    if (3..=5).contains(&t.kind)
        && let Some(e) = fact(s, id, l)
    {
        return Some(e);
    }
    if t.kind == 0 && matches!(l.act, 0 | 7..=10 | 13) {
        let all = l.targets == NONE && t.arg != id && s.here(t.arg);
        if !all && !l.specified(t.arg) {
            return problem(21);
        }
    }
    if accepted == 512 && l.answered(s, id) == NONE {
        return problem(22);
    }
    None
}
pub(super) fn check(c: &mut Call, s: Scene, id: u32, l: Label) -> Check {
    let targets = c.table(1)?;
    let answer = fields(s, l)
        .or_else(|| shape(l, targets))
        .or_else(|| list(s, id, targets));
    if let Some(issue) = answer {
        return c.emit(issue);
    }
    let ids = (0..targets.n).fold(0u32, |t, j| t | (1 << targets.at(j, 0)));
    require(
        l.targets == ids || l.targets == NONE && ids == 0,
        Fault::Conflict,
    )?;
    let result = reach(s, id, l).or_else(|| topic(s, id, l));
    c.emit(result.unwrap_or([NONE, NONE]))
}
