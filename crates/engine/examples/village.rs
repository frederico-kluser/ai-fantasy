//! Observe or continue a village without a web client or an external service.
//! See docs/engineering/native-migration.md for supervised commands.
use hermeneutic_core::{
    Error, Gpu, Output,
    village::{Density, Plan, Village},
};
use std::{
    fs::{self, File, OpenOptions},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    process::ExitCode,
};

type Result<T> = std::result::Result<T, String>;

fn check<T>(result: std::result::Result<T, Error>) -> Result<T> {
    result.map_err(|e| format!("a simulação foi recusada ({e:?})"))
}
fn number(text: &str) -> Result<u32> {
    text.parse().map_err(|_| "inteiro fora do intervalo".into())
}
fn create(g: &Gpu, args: &[&str]) -> Result<Output> {
    let [pop, density, lo, hi, days] = args else {
        return Err("faltam dados de fundação".into());
    };
    let profile = match *density {
        "quiet" => Density::Quiet,
        "routine" => Density::Routine,
        "fair" => Density::Fair,
        "crisis" => Density::Crisis,
        _ => return Err("perfil inválido".into()),
    };
    let plan = Plan::new(
        number(pop)?,
        profile,
        [number(lo)?, number(hi)?],
        number(days)?,
    );
    check(g.villages(&[plan], 256))
}
fn publish(path: &str, v: Village<'_>) -> std::io::Result<()> {
    let dest = Path::new(path);
    let dir = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let tmp = dir.join(format!(".hc-{}.part", std::process::id()));
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let staged = v
        .save(&mut output)
        .and_then(|_| output.sync_all())
        .and_then(|_| fs::hard_link(&tmp, dest));
    drop(output);
    fs::remove_file(tmp)?;
    staged?;
    File::open(dir)?.sync_all()
}
fn snapshot(out: &Output) -> Result<Village<'_>> {
    out.village(0)
        .ok_or_else(|| "resposta sem vila válida".into())
}
fn report(out: &Output) -> Result<()> {
    let v = snapshot(out)?;
    let [turns, work, _, meetings, meals, operations, ..] = v.totals();
    println!(
        "dia={} vivos={} fundadores={} lares={} turnos={turns} trabalho={work} encontros={meetings} refeições={meals} eventos={operations} próximo={} gpu_ns={} buffer_bytes={}",
        v.days(),
        v.living(),
        v.population(),
        v.households(),
        v.next(),
        out.timing.gpu_ns,
        out.timing.buffer_bytes
    );
    Ok(())
}
fn save(out: &Output, path: &str) -> Result<()> {
    publish(path, snapshot(out)?).map_err(|e| format!("publicação da vila ({e})"))?;
    report(out)
}
fn open(g: &Gpu, path: &str) -> Result<Output> {
    let source = File::open(path).map_err(|_| "leitura da vila")?;
    check(g.reopen(source, 256))
}
fn observe(v: Village<'_>, kind: &str, i: u32) -> Result<()> {
    match kind {
        "person" => println!("{:?}", v.resident(i).ok_or("pessoa ausente")?),
        "home" => println!("{:?}", v.household(i).ok_or("lar ausente")?),
        "day" => {
            let day = v.day(i).ok_or("dia ausente")?;
            let counts = day.counts();
            println!(
                "indicadores={counts:?} fases={:?} rotação={:?}",
                day.phases(),
                day.rotation()
            );
            for j in 0..counts[2].min(60) {
                println!("{:?}", day.choice(j).ok_or("intenção")?)
            }
            for j in 0..counts[7].min(6) {
                println!("{:?}", day.purchase(j).ok_or("compra")?)
            }
        }
        _ => return Err("consulta desconhecida".into()),
    }
    Ok(())
}
fn client(args: &[&str]) -> Result<()> {
    let [guard, root, cmd @ ..] = args else {
        return Err("faltam o supervisor e o módulo".into());
    };
    let g = check(Gpu::open(guard, root))?;
    match cmd {
        ["new", params @ .., dest] => save(&create(&g, params)?, dest),
        ["next", path, day, dest] => {
            let original = open(&g, path)?;
            let v = snapshot(&original)?;
            save(&check(g.advance(&[(v, number(day)?)], 256))?, dest)
        }
        ["read", path] => report(&open(&g, path)?),
        ["read", path, kind, index] => observe(snapshot(&open(&g, path)?)?, kind, number(index)?),
        _ => Err("ação desconhecida".into()),
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match client(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!(
                "Erro: {reason} — Solução: confira as entradas e os caminhos em docs/engineering/native-migration.md"
            );
            ExitCode::FAILURE
        }
    }
}
