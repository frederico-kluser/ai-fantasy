//! Review an ordered proposal offline, or confirm integration against GitHub.

mod card;
mod git;
mod index;
mod live;
mod receipt;

#[cfg(test)]
mod tests;

use std::process::Command;

use index::{Link, Plan, Row};

type Check<T> = Result<T, String>;

fn require(ok: bool, field: impl Into<String>) -> Check<()> {
    if ok { Ok(()) } else { Err(field.into()) }
}

fn is_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn run(cmd: &mut Command, label: &str) -> Check<String> {
    let output = cmd
        .output()
        .map_err(|_| format!("ferramenta ausente {label}"))?;
    require(output.status.success(), label)?;
    String::from_utf8(output.stdout)
        .map(|s| s.trim_end().to_owned())
        .map_err(|_| label.into())
}

struct Proposal<'a> {
    base: &'a str,
    head: &'a str,
    number: &'a str,
    branch: &'a str,
}

/// Check committed Git objects. Only `next` authorizes a new task, after live checks.
/// Returns `None` for invalid command syntax.
///
/// # Errors
///
/// Invalid evidence or any unavailable input blocks progress.
pub fn check(args: &[&str]) -> Option<Check<String>> {
    match args {
        ["audit"] => Some(inspect(None, false)),
        ["next"] => Some(inspect(None, true)),
        ["pr", base, head, number, branch] if is_hex(base, 40) && is_hex(head, 40) => {
            Some(inspect(
                Some(Proposal {
                    base,
                    head,
                    number,
                    branch,
                }),
                false,
            ))
        }
        _ => None,
    }
}

fn inspect(pr: Option<Proposal<'_>>, online: bool) -> Check<String> {
    git::checkout()?;
    let plan = Plan::read(&git::file("HEAD", "ROADMAP.md")?)?;
    let branches = cards(&plan)?;
    let reference = pr.as_ref().map_or("HEAD", |p| p.base);
    let candidate = pr
        .as_ref()
        .map(|p| compare(&plan, p))
        .transpose()?
        .flatten();
    check_files(&plan)?;
    for (i, row) in plan.rows.iter().take(plan.frontier()).enumerate() {
        for link in row.evidence() {
            let event = pr
                .as_ref()
                .filter(|_| candidate.and_then(Row::latest) == Some(link));
            let context = Review {
                event,
                reference,
                online,
            };
            prove(row, link, &branches[i], &context).map_err(|s| format!("{} {s}", row.id))?;
        }
    }
    let prefix = plan.progress();
    if online {
        let current = plan.first()?;
        live::ready(&plan).map_err(|s| format!("{current} {s}"))?;
        return Ok(format!("{prefix} · autorizado {current}\n"));
    }
    let state = candidate
        .map(|r| format!("candidata {}", r.id))
        .unwrap_or_else(|| "auditoria".into());
    Ok(format!("{state} {prefix} · sem autorização\n"))
}

fn cards(plan: &Plan) -> Check<Vec<String>> {
    plan.rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            git::file("HEAD", &row.card_path())
                .and_then(|text| card::verify(plan, i, &text))
                .map_err(|message| format!("{} {message}", row.id))
        })
        .collect()
}

fn compare<'a>(plan: &'a Plan, pr: &Proposal<'_>) -> Check<Option<&'a Row>> {
    let base = Plan::read(&git::file(pr.base, "ROADMAP.md")?)?;
    let candidate = plan.candidate(&base)?;
    if candidate.is_none() {
        require(
            !plan
                .rows
                .iter()
                .any(|r| pr.branch.contains(&format!("/{}-", r.id.to_lowercase()))),
            "branch de tarefa sem novo receipt ou conferência",
        )?;
    }
    Ok(candidate)
}

struct Review<'a> {
    event: Option<&'a Proposal<'a>>,
    reference: &'a str,
    online: bool,
}

fn prove(row: &Row, link: &Link, branch: &str, review: &Review<'_>) -> Check<()> {
    let proof = git::read(link, &row.id)?;
    if let Some(pr) = review.event {
        git::proposal(pr, &proof, branch, link)?;
        return git::tree(pr.head, &proof, link, row);
    }
    let commit = git::integration(review.reference, &proof, link, row)?;
    git::tree(&commit, &proof, link, row)?;
    if review.online {
        live::confirm(&link.number, branch, &proof, &commit)?;
    }
    Ok(())
}

fn check_files(plan: &Plan) -> Check<()> {
    let files = git::git(&[
        "ls-tree",
        "-r",
        "--name-only",
        "HEAD",
        "--",
        "docs/evaluation",
    ])?;
    let linked: std::collections::BTreeSet<_> = plan
        .rows
        .iter()
        .flat_map(Row::evidence)
        .map(|l| l.path.as_str())
        .collect();
    for path in files
        .lines()
        .filter(|s| s.ends_with("-gpu.md") || s.ends_with("-sim.md"))
    {
        let id = path
            .split('/')
            .next_back()
            .and_then(|s| {
                s.strip_suffix("-gpu.md")
                    .or_else(|| s.strip_suffix("-sim.md"))
            })
            .and_then(|s| s.get(11..))
            .unwrap_or("fila")
            .to_ascii_uppercase();
        require(
            linked.contains(path),
            format!("{id} receipt duplicado ou sem vínculo {path}"),
        )?;
    }
    Ok(())
}
