//! Audit the society DAG and the native receipts, or verify integration on GitHub.

mod card;
mod dag;
mod git;
mod index;
mod live;
mod receipt;
mod society;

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

/// Check committed Git objects. Only live checks authorize development or settlement.
/// Returns `None` for invalid command syntax.
///
/// # Errors
///
/// Invalid evidence or any unavailable input blocks progress.
pub fn check(args: &[&str]) -> Option<Check<String>> {
    match args {
        ["audit"] => Some(inspect(None, None)),
        ["next"] => Some(inspect(None, Some(Action::Develop))),
        ["qualify"] => Some(inspect(None, Some(Action::Qualify))),
        ["pr", base, head, number, branch] if is_hex(base, 40) && is_hex(head, 40) => {
            Some(inspect(
                Some(Proposal {
                    base,
                    head,
                    number,
                    branch,
                }),
                None,
            ))
        }
        _ => None,
    }
}

enum Action {
    Develop,
    Qualify,
}

fn inspect(pr: Option<Proposal<'_>>, action: Option<Action>) -> Check<String> {
    git::checkout()?;
    let plan = society::native("HEAD")?;
    let branches = cards(&plan)?;
    let candidate = pr
        .as_ref()
        .map(|p| compare(&plan, p))
        .transpose()?
        .flatten();
    let graph = society::read(&plan, pr.as_ref(), candidate.is_some())?;
    check_files(&plan)?;
    verify_prefix(&plan, &branches, pr.as_ref(), candidate, action.is_some())?;
    let mut prefix = plan.progress();
    if let Some(graph) = &graph {
        let roots = society::available(graph, &plan);
        prefix = format!("acervo {prefix} · DAG disponíveis · {roots}");
        if matches!(action, Some(Action::Develop)) {
            live::ready(&plan)?;
            require(!roots.is_empty(), "DAG sem tarefas disponíveis")?;
            return Ok(format!("autorizado · {prefix}\n"));
        }
    }
    if let Some(action) = action {
        let (label, current) = match action {
            Action::Develop => ("autorizado", plan.first()?),
            Action::Qualify => ("aceite físico autorizado", plan.qualification()?),
        };
        live::ready(&plan).map_err(|s| format!("{current} {s}"))?;
        return Ok(format!("{prefix} · {label} {current}\n"));
    }
    let state = candidate
        .map(|r| format!("candidata {}", r.id))
        .unwrap_or_else(|| "auditoria".into());
    Ok(format!("{state} {prefix} · sem autorização\n"))
}

fn verify_prefix(
    plan: &Plan,
    branches: &[String],
    pr: Option<&Proposal<'_>>,
    candidate: Option<&Row>,
    online: bool,
) -> Check<()> {
    let reference = pr.map_or("HEAD", |p| p.base);
    for (i, row) in plan.rows.iter().take(plan.frontier()).enumerate() {
        for link in row.evidence() {
            let event = pr.filter(|_| candidate.and_then(Row::latest) == Some(link));
            let context = Review {
                event,
                reference,
                online,
            };
            prove(row, link, &branches[i], &context).map_err(|s| format!("{} {s}", row.id))?;
        }
    }
    Ok(())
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
    let base = society::native(pr.base)?;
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
