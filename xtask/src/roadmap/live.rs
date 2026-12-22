//! The only code path which can authorize work reads GitHub, without overrides.

use std::process::Command;

use super::{Check, git, index::Plan, receipt::Proof, require, run};

const REPO: &str = "frederico-kluser/ai-fantasy";
const INFO: &str =
    "state,reviewDecision,baseRefOid,baseRefName,headRefName,mergeCommit,statusCheckRollup";
const PR_QUERY: &str = r#"[.state, (.reviewDecision // ""), .baseRefName,.baseRefOid,
.headRefName,.mergeCommit.oid,([.statusCheckRollup[] |
select(.name=="build" and .workflowName=="CI") | .status+"-"+.conclusion] | join(","))]|@tsv"#;

fn gh(args: &[&str]) -> Check<String> {
    let mut command = Command::new("gh");
    command
        .env("GH_HOST", "github.com")
        .env("GH_PROMPT_DISABLED", "1");
    run(command.args(args), "gh prova indisponível")
}

fn api(path: &str, filter: &str) -> Check<String> {
    gh(&[
        "api",
        "--paginate",
        &format!("repos/{REPO}/{path}"),
        "--jq",
        filter,
    ])
}

pub(super) fn confirm(number: &str, branch: &str, proof: &Proof, commit: &str) -> Check<()> {
    let status = gh(&[
        "pr", "view", number, "--repo", REPO, "--json", INFO, "--jq", PR_QUERY,
    ])?;
    review(&status, &proof.base, branch, commit)?;
    let path = format!("pulls/{number}/commits?per_page=100");
    let commits = api(&path, ".[]|[.sha,.commit.tree.sha]|@tsv")?;
    revision(&commits, &proof.revision, &proof.tree)?;
    let last = commits
        .lines()
        .next_back()
        .and_then(|line| line.split_once('\t'));
    let tree = git::rev(&format!("{commit}^{{tree}}"))?;
    require(last.is_some_and(|(_, t)| t == tree), "tree PR/squash")
}

pub(super) fn review(answer: &str, base: &str, branch: &str, commit: &str) -> Check<()> {
    let fields: Vec<_> = answer.split('\t').collect();
    let [state, review, target, parent, source, merged, check] = fields.as_slice() else {
        return Err("pr campos ausentes".into());
    };
    require(*state == "MERGED" && *target == "main", "pr integração")?;
    require(matches!(*review, "" | "APPROVED"), "pr revisão pendente")?;
    require(
        [*parent, *source, *merged] == [base, branch, commit],
        "pr base/branch/squash",
    )?;
    require(
        *check == "COMPLETED-SUCCESS",
        "pr build pendente ou reprovado",
    )
}

pub(super) fn revision(commits: &str, source: &str, tree: &str) -> Check<()> {
    let expected = format!("{source}\t{tree}");
    require(
        commits.lines().any(|line| line == expected),
        "revision tree do PR",
    )
}

pub(super) fn ready(plan: &Plan) -> Check<()> {
    let ids = api(
        "issues?state=open&per_page=100",
        r#".[] | select(.pull_request==null and (.title|startswith("[bloqueio]"))) |
        ((.title|split(" "))[1] // "?")"#,
    )?;
    regressions(plan, &ids)?;
    let sha = git::rev("HEAD")?;
    require(
        git::rev("refs/remotes/origin/main")? == sha,
        "origin/main desatualizada",
    )?;
    let checks = format!("commits/{sha}/check-runs?check_name=build&filter=latest");
    let runs = api(
        &checks,
        ".check_runs[]|[.app.slug,.status,.conclusion]|@tsv",
    )?;
    build(&runs)?;
    let current = api("git/ref/heads/main", ".object.sha")?;
    require(current == sha, "main remota desatualizada")
}

pub(super) fn regressions(plan: &Plan, open: &str) -> Check<()> {
    for row in &plan.rows {
        if open.lines().any(|id| id == row.id) {
            return Err(format!("{} regressão aberta", row.id));
        }
    }
    require(open.is_empty(), "regressão com ID desconhecido")
}

pub(super) fn build(status: &str) -> Check<()> {
    require(
        status == "github-actions\tcompleted\tsuccess",
        "main build ausente, pendente ou reprovado",
    )
}
