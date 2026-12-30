//! Hardware-only comparison across widths, nonzero keys, carry bits and row order.
use hermeneutic_core::{Error, LocalGpu};

fn check(gpu: &LocalGpu) -> Result<(), Error> {
    let rows = [
        [0; 6],
        [u32::MAX; 6],
        [305419896, 2596069104, 1073743104, 775, 42, 1000],
        [305419896, 2596069104, 1107296768, 775, 42, 1000],
    ];
    let baseline = gpu.counters(&rows, 64)?;
    assert_eq!(
        baseline[0],
        [1713891541, 3781805453, 3159862348, 2600524760]
    );
    assert_ne!(baseline[0], baseline[1]);
    // The historical draw vectors record their exact addresses and first words.
    assert_eq!(baseline[2][0], 122614068);
    assert_eq!(baseline[3][0], 213318415);
    let input: Vec<_> = rows.into_iter().rev().cycle().take(1025).collect();
    let expected: Vec<_> = baseline.into_iter().rev().cycle().take(1025).collect();
    for width in [64, 128, 256] {
        assert_eq!(gpu.counters(&input, width)?, expected);
        println!("{:?} rows=1025 width={width} verified", gpu.backend());
    }
    Ok(())
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    if let Err(error) = LocalGpu::open(worker, root).and_then(|gpu| check(&gpu)) {
        eprintln!("Erro: lote local recusado ({error:?}) — Solução: confira o supervisor e a GPU");
        std::process::exit(1);
    }
}
