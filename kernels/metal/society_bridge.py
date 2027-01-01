"""Specialize one closed HCS1 entry per reviewed Rust program."""
from history_bridge import inline

# Program ID, reviewed terminal trap count and rule source identity.
PROGRAMS = {
    "agenda": (1, 32, "ab430062628173636aaf7aedc9eae57ada4d07439544d8136ed9347d7b9891af"),
}
SOURCES = {
    "kernels/metal/society.rs.in": "27ef5be77691848d62a85206fc8d6d9bdd73d01c0ce6ac271f453d37babd37fb",
    "kernels/src/society/page.rs": "bea1b2d289cf2f7f94715fdba6c79cd84db69cc2118fbdd110dfdadb0dbe61ae",
    **{f"kernels/src/society/{name}.rs": data[2] for name, data in PROGRAMS.items()},
}


def stage(path, texts, once):
    template = texts["kernels/metal/society.rs.in"]
    for name, (tag, _, _) in PROGRAMS.items():
        code = once(once(template, "__PROGRAM__", str(tag)), "__NAME__", name)
        (path / f"{name}.rs").write_text(code)
    for name in ("page", *PROGRAMS):
        source = texts[f"kernels/src/society/{name}.rs"]
        (path / f"ops/{name}.rs").write_text(inline(source))
