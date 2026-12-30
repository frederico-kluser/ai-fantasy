//! Price memory probes offline or compare two completed Metal diagnostics.
//! Only the physical supervisor can admit work using live sensor readings.

mod metal;

use hermeneutic_memory::{Budget, Cost, Limits, Reading, Refusal, probe};

const NOTHING: Cost = Cost {
    device: 0,
    pinned: 0,
    pageable: 0,
};
const CEILINGS: Budget = Budget {
    limits: Limits::PROBE,
    context: NOTHING,
    reading: Reading {
        used: NOTHING,
        device: u64::MAX,
        ram: u64::MAX,
    },
};

/// Price a probe or compare plain and instrumented Apple M1 diagnostics.
pub fn command(args: &[&str]) -> Option<Result<String, String>> {
    let (rows, reader) = match args {
        ["--metal-audit", plain, checked] => return Some(metal::audit(plain, checked)),
        [rows] => (rows, false),
        [rows, "--reader"] => (rows, true),
        _ => return None,
    };
    let digits = rows.bytes().all(|b| b.is_ascii_digit());
    Some(price(rows.parse().ok().filter(|_| digits)?, reader))
}

fn price(rows: u64, reader: bool) -> Result<String, String> {
    let plan = probe::plan(reader);
    let largest = CEILINGS.largest(&plan).unwrap_or(0);
    let refuse = |cause| format!("lote recusado, {cause}, o maior perfil tem {largest} linhas");
    let price = plan
        .price(rows)
        .map_err(|e| refuse(format!("dimensões inválidas ({e:?})")))?;
    CEILINGS.admit(&price).map_err(|refused| {
        let reasons: Vec<_> = refused.iter().map(Refusal::to_string).collect();
        refuse(reasons.join("; "))
    })?;
    Ok(format!("{price}rows={rows} largest={largest}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_profile_that_fits_when_priced_then_the_request_and_the_largest_one_are_shown() {
        let report = command(&["4096", "--reader"]).unwrap().unwrap();

        assert!(report.contains("\nphase=step device=12582912 pinned=0 pageable=0\n"));
        assert!(report.ends_with("\nrows=4096 largest=190649\n"));
    }

    #[test]
    fn given_one_row_over_the_ceiling_when_priced_then_the_missing_bytes_are_named() {
        assert!(command(&["381300"]).unwrap().is_ok());
        assert_eq!(
            command(&["381301"]).unwrap().unwrap_err(),
            "lote recusado, a fase step pede 20971520 bytes e o teto Buffers aceita 16777216, \
             faltam 4194304, o maior perfil tem 381300 linhas"
        );
    }

    #[test]
    fn given_dimensions_beyond_the_type_when_priced_then_they_are_refused() {
        let refused = command(&["18446744073709551615"]).unwrap().unwrap_err();

        assert!(refused.starts_with("lote recusado, dimensões inválidas ("));
        assert!(refused.ends_with("o maior perfil tem 381300 linhas"));
    }

    #[test]
    fn given_malformed_arguments_when_parsed_then_nothing_is_priced() {
        for args in [
            &[][..],
            &["+5"],
            &["5", "--x"],
            &["5", "--reader", "9"],
            &[""],
        ] {
            assert!(command(args).is_none());
        }
    }
}
