//! Trace a local GPU pilot and compare it with the frozen annual records.

#[path = "support/projection.rs"]
mod projection;
#[path = "check_local_village/proof.rs"]
mod proof;

use hermeneutic_core::{
    Error, LocalGpu,
    village::{Choice, Density, Plan, Purchase, Village, VillageBatch},
};
use std::{
    fs::{self, File},
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::ExitCode,
};

const PTX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
const KEY: [u32; 2] = [773300, 7703];
type Check<T> = Result<T, String>;

fn device<T>(phase: &str, result: Result<T, Error>) -> Check<T> {
    result.map_err(|e| format!("{phase} ({e:?})"))
}

fn saved(v: Village<'_>) -> Vec<u8> {
    let mut bytes = Vec::new();
    v.save(&mut bytes).expect("HCV1 em memória");
    bytes
}

fn compare(left: &[u8], right: &[u8], day: u32) -> Check<()> {
    if left != right {
        let offset = left.iter().zip(right).take_while(|(a, b)| a == b).count();
        return Err(format!("HCV1 divergente no byte {offset} do dia {day}"));
    }
    Ok(())
}

fn profile(days: u32) -> Plan {
    Plan::new(300, Density::Crisis, KEY, days)
}

fn show_day(v: Village<'_>) {
    let h = v.household(0).unwrap();
    let [turns, work, _, encounters, meals, operations, ..] = v.totals();
    println!(
        "Dia {:3} · {} vivos · lar 0 com {} moedas e dívida de {} · {turns} turnos, {work} de trabalho, {encounters} encontros, {meals} refeições e {operations} operações acumuladas.",
        v.days(),
        v.living(),
        h.balance[0],
        h.debt
    );
}

fn crisis(before: Village<'_>, after: Village<'_>) {
    assert_eq!((before.living(), after.living()), (300, 298));
    assert_eq!((before.credit(), after.credit()), ([5, 0], [5, 5]));
    let resident = before.resident(0).unwrap();
    let lost = after.resident(0).unwrap();
    assert!(!resident.dead && lost.dead);
    assert_eq!(resident.experience, lost.experience);
    let day = after.day(120).unwrap();
    let counts = day.counts();
    assert_eq!([counts[2], counts[12], counts[13]], [60, 2, 2]);
    let choice = (0..counts[2])
        .filter_map(|i| day.choice(i))
        .find(|c| c.initiated)
        .unwrap();
    let purchase = day.purchase(0).unwrap();
    let message = report(after.days(), counts, after.credit(), choice, purchase);
    println!("{message}");
}

fn report(
    day: u32,
    counts: [u32; 16],
    credit: [u32; 2],
    choice: Choice,
    purchase: Purchase,
) -> String {
    assert_eq!(choice.contact, choice.met);
    assert!(purchase.cost > 0);
    let [opened, paid] = credit;
    let (present, meetings) = (counts[2], counts[6]);
    let (losses, denied) = (counts[12], counts[13]);
    let actor = choice.actor;
    let peer = choice.met.unwrap();
    let Purchase {
        buyer,
        vendor,
        cost,
        household,
        ..
    } = purchase;
    format!(
        "Crise programada no dia {day}. Mortes {losses}, despejos negados {denied}, empréstimos pagos {paid} de {opened}.\n\
        Com {present} presentes houve {meetings} encontros. O morador {actor} procurou o morador {peer} e os dois se encontraram.\n\
        O morador {buyer} comprou uma refeição do lar {vendor} por {cost} moedas do lar {household}."
    )
}

fn show(gpu: &LocalGpu) -> Check<VillageBatch> {
    let plans = [0, 120, 121, 181, 365].map(profile);
    let timeline = device("fundação", gpu.villages(&plans, 128))?;
    let first = timeline.village(0).unwrap();
    println!(
        "Vila em {:?}, semente {KEY:?}. {} fundadores em {} lares. O morador 0 vive no lar {}.",
        gpu.backend(),
        first.population(),
        first.households(),
        first.resident(0).unwrap().home
    );
    for i in 0..timeline.count() {
        show_day(timeline.village(i).unwrap());
    }
    crisis(timeline.village(1).unwrap(), timeline.village(2).unwrap());
    let end = timeline.village(4).unwrap();
    assert_eq!((end.totals()[5], end.next()), (112362, 124));
    println!(
        "Próxima rotação {}. SHA-256 da projeção anual {}.",
        end.next(),
        projection::hash(end)
    );
    Ok(timeline)
}

fn recover(gpu: &LocalGpu, cut: Village<'_>, dir: Option<&Path>) -> Check<VillageBatch> {
    if let Some(dir) = dir {
        let path = dir.join("day-181.hcv");
        cut.publish(&path)
            .map_err(|e| format!("gravação do dia 181 ({e})"))?;
        let file = File::open(path).map_err(|e| format!("leitura do dia 181 ({e})"))?;
        return device("reabertura", gpu.reopen(file, 64));
    }
    device("reabertura", gpu.reopen(saved(cut).as_slice(), 64))
}

fn continuation(gpu: &LocalGpu, timeline: &VillageBatch, dir: Option<&Path>) -> Check<()> {
    let cut = timeline.village(3).unwrap();
    let original = timeline.village(4).unwrap();
    let restored = recover(gpu, cut, dir)?;
    let prior = restored.village(0).unwrap();
    let observed = saved(prior);
    compare(&saved(cut), &observed, cut.days())?;
    assert_eq!(prior.resident(0), cut.resident(0));
    let branch = device("continuação", gpu.advance(&[(prior, 365)], 256))?;
    let end = branch.village(0).unwrap();
    let continued = saved(end);
    compare(&saved(original), &continued, end.days())?;
    assert!(observed == saved(prior));
    if let Some(dir) = dir {
        end.publish(dir.join("day-365.hcv"))
            .map_err(|e| format!("gravação do dia 365 ({e})"))?;
    }
    println!(
        "Reabrir, observar e continuar por {} dias preservou os {} bytes do ano direto.",
        end.days() - prior.days(),
        continued.len()
    );
    Ok(())
}

fn check(mut args: impl Iterator<Item = std::ffi::OsString>) -> Check<()> {
    let worker = args.next().ok_or("falta o caminho de hc-guard")?;
    let dir = args.next().map(PathBuf::from);
    if args.next().is_some() {
        return Err("argumentos excedentes".into());
    }
    if let Some(path) = &dir {
        fs::DirBuilder::new()
            .mode(0o700)
            .create(path)
            .map_err(|e| format!("pasta de saída ({e})"))?;
    }
    let gpu = device("abertura", LocalGpu::open(worker, PTX))?;
    let timeline = show(&gpu)?;
    continuation(&gpu, &timeline, dir.as_deref())?;
    for width in [64, 128, 256] {
        proof::references(&gpu, width)?;
    }
    proof::controls(&gpu, &timeline)
}

fn main() -> ExitCode {
    match check(std::env::args_os().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!(
                "Erro: {reason} — Solução: confira o supervisor, a margem de memória e o diretório novo em docs/engineering/native-metal-village.md"
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "check_local_village/tests.rs"]
mod tests;
