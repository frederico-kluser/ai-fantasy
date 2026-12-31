//! Observe or continue a village without a web client or an external service.
//! See docs/engineering/native-migration.md for supervised commands.
use hermeneutic_core::{
    Error,
    village::{Density, Plan, Village},
};
#[cfg(not(target_os = "macos"))]
use hermeneutic_core::{Gpu, Output};
#[cfg(target_os = "macos")]
use hermeneutic_core::{LocalGpu as Gpu, village::VillageBatch as Output};
use std::{fs::File, process::ExitCode};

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
fn snapshot(out: &Output) -> Result<Village<'_>> {
    out.village(0)
        .ok_or_else(|| "resposta sem vila válida".into())
}
fn report(out: &Output) -> Result<()> {
    let v = snapshot(out)?;
    let [turns, work, _, meetings, meals, operations, ..] = v.totals();
    #[cfg(target_os = "macos")]
    let transport = "backend=metal".to_owned();
    #[cfg(not(target_os = "macos"))]
    let transport = format!(
        "gpu_ns={} buffer_bytes={}",
        out.timing.gpu_ns, out.timing.buffer_bytes
    );
    println!(
        "dia={} vivos={} fundadores={} lares={} turnos={turns} trabalho={work} encontros={meetings} refeições={meals} eventos={operations} próximo={} {transport}",
        v.days(),
        v.living(),
        v.population(),
        v.households(),
        v.next(),
    );
    Ok(())
}
fn save(out: &Output, path: &str) -> Result<()> {
    snapshot(out)?
        .publish(path)
        .map_err(|e| format!("publicação da vila ({e})"))?;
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
type Arguments<'a> = (&'a str, &'a str, bool, &'a [&'a str]);

fn arguments<'a>(args: &'a [&'a str]) -> Result<Arguments<'a>> {
    let [guard, root, cmd @ ..] = args else {
        return Err("faltam o supervisor e o módulo".into());
    };
    match cmd.strip_prefix(&["--local-cuda"]) {
        Some(local) => Ok((guard, root, true, local)),
        None => Ok((guard, root, false, cmd)),
    }
}

fn open_client(guard: &str, root: &str, local_cuda: bool) -> Result<Gpu> {
    if local_cuda {
        #[cfg(target_os = "macos")]
        return Err("CUDA indisponível no macOS".into());
        #[cfg(not(target_os = "macos"))]
        return check(Gpu::open_local_cuda(guard, root));
    }
    check(Gpu::open(guard, root))
}

fn client(args: &[&str]) -> Result<()> {
    let (guard, root, local, cmd) = arguments(args)?;
    let g = open_client(guard, root, local)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn given_a_mac_when_opening_the_default_client_then_select_metal() {
        let gpu = open_client("worker", "root", false).unwrap();
        assert_eq!(gpu.backend(), hermeneutic_core::Backend::Metal);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn given_a_mac_when_requesting_cuda_then_refuse_before_submission() {
        assert!(open_client("worker", "root", true).is_err());
    }

    #[test]
    fn given_local_cuda_when_parsing_the_client_then_keep_the_complete_operation() {
        let words = ["worker", "root", "--local-cuda", "read", "village.hc"];
        assert_eq!(arguments(&words), Ok(("worker", "root", true, &words[3..])));
    }

    #[test]
    fn given_no_option_when_parsing_the_client_then_preserve_the_reference_profile() {
        let words = ["worker", "root", "new", "300"];
        assert_eq!(
            arguments(&words),
            Ok(("worker", "root", false, &words[2..]))
        );
        assert!(arguments(&["worker"]).is_err());
    }
}
