//! Read only the literal library map. Never run Python from a proposal.
use super::{Check, file, require};
use crate::roadmap::is_hex;
use std::collections::BTreeMap;

const INVALID: &str = "module Metal sem LIBRARIES canônica";

pub(super) fn reviewed(tree: &str, memory: bool, module: &str) -> Check<()> {
    let source = file(tree, "kernels/metal/build.py").map_err(|_| INVALID)?;
    let table = libraries(&source)?;
    let mut matches = table.iter().filter(|(_, hash)| **hash == module);
    let (family, _) = matches.next().ok_or("module Metal fora de LIBRARIES")?;
    require(matches.next().is_none(), "module Metal ambíguo")?;
    require(
        !memory || *family == "memory",
        "module Metal da família errada",
    )
}

fn libraries(source: &str) -> Check<BTreeMap<&str, &str>> {
    let mut lines = source.lines().skip_while(|line| !binding(line));
    require(lines.next() == Some("LIBRARIES = {"), INVALID)?;
    let mut table = BTreeMap::new();
    for line in lines.by_ref() {
        if line == "}" {
            require(!lines.any(binding), INVALID)?;
            return Ok(table);
        }
        let (family, digest) = line
            .strip_prefix("    \"")
            .and_then(|s| s.strip_suffix("\","))
            .and_then(|s| s.split_once("\": \""))
            .ok_or(INVALID)?;
        require(valid_family(family), INVALID)?;
        require(is_hex(digest, 64), INVALID)?;
        require(table.insert(family, digest).is_none(), INVALID)?;
    }
    Err(INVALID.into())
}

fn valid_family(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn binding(line: &str) -> bool {
    line.trim_start().starts_with("LIBRARIES")
}

#[cfg(test)]
mod tests {
    use super::libraries;

    const BUILD: &str = include_str!("../../../../kernels/metal/build.py");

    #[test]
    fn given_the_build_script_when_reading_its_map_then_only_the_library_identity_is_used() {
        let map = libraries(BUILD).unwrap();
        let memory = map["memory"];
        let (air, libraries) = BUILD.split_once("LIBRARIES = {").unwrap();
        assert!(!air.contains(memory));
        assert!(libraries.contains(&format!("\"memory\": \"{memory}\"")));
    }

    #[test]
    fn given_an_extra_reviewed_family_when_parsing_then_the_memory_entry_still_resolves() {
        let source = BUILD.replace("\"dispatch\":", "\"auxiliary\":");
        let table = libraries(&source).unwrap();
        assert_eq!(table["memory"], libraries(BUILD).unwrap()["memory"]);
    }

    #[test]
    fn given_an_ambiguous_or_unfinished_metal_table_when_parsing_then_reject_it() {
        assert!(libraries(&BUILD.repeat(2)).is_err());
        assert!(libraries(&format!("{BUILD}\nLIBRARIES.clear()")).is_err());
        assert!(libraries("LIBRARIES = {\n").is_err());
    }
}
