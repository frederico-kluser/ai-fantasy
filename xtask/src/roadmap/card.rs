//! Cross-check the index against each task's content.

use super::index::{Plan, Row};
use super::{Check, require};

pub(super) fn verify(plan: &Plan, i: usize, text: &str) -> Check<String> {
    let row = &plan.rows[i];
    let id = &row.id;
    let heading = format!("# {id} — {}", row.title);
    require(text.lines().next() == Some(&heading), "título")?;
    let number = format!("{:03} de {}.", i + 1, plan.rows.len());
    require(field(text, "Ordem")? == number, "ordem")?;
    check_edges(plan, i, text)?;
    scenarios(section(text, "Testes obrigatórios")?)?;
    criteria(section(text, "Critérios de aceite bloqueantes")?, row)?;
    receipt(text, row)?;
    let branch = field(text, "Branch")?
        .strip_prefix('`')
        .and_then(|s| s.strip_suffix("`."))
        .ok_or("branch")?;
    require(
        branch.contains(&format!("/{}-", id.to_ascii_lowercase())),
        "branch",
    )?;
    Ok(branch.into())
}

fn field<'a>(text: &'a str, name: &str) -> Check<&'a str> {
    let prefix = format!("- **{name}** — ");
    let mut fields = text.lines().filter_map(|s| s.strip_prefix(&prefix));
    let value = fields.next().ok_or(name)?;
    require(fields.next().is_none(), name)?;
    Ok(value)
}

fn check_edges(plan: &Plan, i: usize, text: &str) -> Check<()> {
    let prior = field(text, "Pré-requisito")?;
    let next = plan.rows.get(i + 1).map(|row| row.id.as_str());
    if let Some(n) = next
        && prior.starts_with(&format!("[{n}]"))
    {
        return Err(format!("ciclo {n}, dependência futura"));
    }
    if i == 0 {
        require(
            prior == "Decisão D-44 e integração deste roteiro.",
            "requer D-44",
        )?;
    } else {
        let p = &plan.rows[i - 1].id;
        require(
            prior == format!("[{p}](<{p}.md>) integrada e comprovada."),
            format!("requer {p}"),
        )?;
    }
    let id = &plan.rows[i].id;
    let end = next
        .map(|n| format!("[{n}](<{n}.md>) e todo o restante da fila."))
        .unwrap_or_else(|| "o encerramento técnico.".into());
    let prefix = format!("**Bloqueio.** Qualquer pendência em `{id}` impede {end}");
    let mut lines = text.lines().filter(|s| s.starts_with("**Bloqueio.**"));
    let ok = lines.next().is_some_and(|s| s.starts_with(&prefix)) && lines.next().is_none();
    require(ok, format!("sucessor {}", next.unwrap_or("encerramento")))
}

fn section<'a>(text: &'a str, name: &str) -> Check<&'a str> {
    let title = format!("\n## {name}\n");
    let mut parts = text.split(&title).skip(1);
    let body = parts.next().ok_or(name)?;
    require(parts.next().is_none(), name)?;
    Ok(body.split("\n## ").next().unwrap_or_default())
}

fn scenarios(text: &str) -> Check<()> {
    let mut items = text.lines().filter(|s| !s.trim().is_empty());
    for n in 1..=3 {
        let label = format!("{n}. ");
        let entry = items.next().and_then(|s| s.strip_prefix(&label));
        require(
            entry.is_some_and(|s| !s.trim().is_empty()),
            format!("T{n} ausente ou fora de ordem"),
        )?;
    }
    require(items.next().is_none(), "T4 inesperado")
}

fn criteria(text: &str, row: &Row) -> Check<()> {
    let items: Vec<_> = text.lines().filter(|s| s.starts_with("- [")).collect();
    require(items.len() == 3, format!("critérios {}/3", items.len()))?;
    for (i, entry) in items.iter().enumerate() {
        let check = entry.strip_prefix("- [x] ");
        let label = check.or_else(|| entry.strip_prefix("- [ ] "));
        require(
            label.is_some_and(|s| !s.trim().is_empty()),
            format!("A{} vazio", i + 1),
        )?;
        require(
            row.link.is_none() || check.is_some(),
            format!("A{} pendente", i + 1),
        )?;
        require(
            row.state != "Conferida" || check.is_none(),
            format!("A{} sem recibo físico", i + 1),
        )?;
    }
    Ok(())
}

fn receipt(text: &str, row: &Row) -> Check<()> {
    let expected = row.link.as_ref().map(|link| link.label());
    let mut receipts = section(text, "Evidência e retomada")?
        .lines()
        .filter(|s| s.starts_with("[Recibo de aceite]"));
    require(
        receipts.next() == expected.as_deref() && receipts.next().is_none(),
        "receipt link",
    )
}
