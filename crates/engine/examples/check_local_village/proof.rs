//! Independent annual projections, altered inputs and transport controls.
use super::{Check, KEY, PTX, compare, device, profile, projection, saved};
use hermeneutic_core::{
    Backend, Error, LocalGpu,
    village::{Density, Plan, Village, VillageBatch},
};

pub(super) fn confirm(index: usize, day: u32, hash: &str) -> Check<()> {
    let column = match day {
        181 => 4,
        365 => 5,
        _ => return Err(format!("horizonte sem referência, dia {day}")),
    };
    let line = projection::REFERENCE
        .lines()
        .nth(index)
        .ok_or("receita ausente")?;
    if line.split_whitespace().nth(column) != Some(hash) {
        return Err(format!(
            "projeção divergente, receita {index}, dia {day}, SHA-256 {hash}"
        ));
    }
    Ok(())
}

pub(super) fn references(gpu: &LocalGpu, width: u32) -> Check<()> {
    let cuts = projection::cases(181);
    let mut plans = projection::cases(365);
    plans.reverse();
    let june = device("dia 181", gpu.villages(&cuts, width))?;
    let direct = device("ano direto", gpu.villages(&plans, width))?;
    let requests: Vec<_> = (0..june.count())
        .map(|i| (june.village(i).unwrap(), 365))
        .collect();
    let branch = device("continuação anual", gpu.advance(&requests, width))?;
    assert_eq!([june.count(), direct.count(), branch.count()], [16; 3]);
    for (i, &(prior, _)) in requests.iter().enumerate() {
        let end = direct.village(15 - i).unwrap();
        confirm(i, 181, &projection::hash(prior))?;
        confirm(i, 365, &projection::hash(end))?;
        compare(&saved(end), &saved(branch.village(i).unwrap()), 365)?;
    }
    println!(
        "Bloco de {width} threads. {} receitas nos dias 181 e 365, {} continuações idênticas.",
        june.count(),
        branch.count()
    );
    Ok(())
}

pub(super) fn controls(gpu: &LocalGpu, timeline: &VillageBatch) -> Check<()> {
    let other = Plan::new(300, Density::Crisis, [KEY[0] + 1, KEY[1]], 365);
    let pair = device(
        "variação da semente",
        gpu.villages(&[other, profile(365)], 64),
    )?;
    let end = timeline.village(4).unwrap();
    compare(&saved(pair.village(1).unwrap()), &saved(end), 365)?;
    let changed = pair.village(0).unwrap();
    let original = end.day(0).unwrap().rotation()[0];
    let alternate = changed.day(0).unwrap().rotation()[0];
    assert_ne!(original, alternate);
    println!("Trocar a semente mudou o primeiro sorteio de {original} para {alternate}.");
    refusals(gpu, end)
}

fn refusals(gpu: &LocalGpu, end: Village<'_>) -> Check<()> {
    let mut bytes = saved(end);
    bytes[1024] ^= 4;
    let corrupted = gpu.reopen(bytes.as_slice(), 128).unwrap_err();
    assert_eq!(corrupted, Error::Diverged);
    let absent = device("controle", LocalGpu::open("/no-such-worker", PTX))?;
    let missing = absent.villages(&[profile(0)], 64).unwrap_err();
    assert_eq!(missing, Error::Worker);
    let invalid = Plan::new(301, Density::Crisis, KEY, 365);
    let refusal = match gpu.backend() {
        Backend::Cuda => Error::Worker,
        Backend::Metal => Error::Shape,
    };
    let mixed = gpu.villages(&[profile(0), invalid], 64).unwrap_err();
    assert_eq!(mixed, refusal);
    println!(
        "O motor recusou o arquivo adulterado, a ausência de supervisor e o lote com uma receita inválida."
    );
    Ok(())
}
