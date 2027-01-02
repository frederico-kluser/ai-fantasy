"""Specialize one closed HCS1 entry per reviewed Rust program."""
from history_bridge import inline

# Program ID, reviewed terminal trap count and rule source identity.
PROGRAMS = {
    "quality": (26, 59, "eb9e0e7b881861b31ff798f77514a7dafa90c6340ee2c286a6b7ed75c30f358d"),
    "bulletins": (25, 45, "5ad885b515669028994fccbfa370a4f157f64d2d34f729b9d8a07724333c8471"),
    "repair": (24, 112, "65710363b0ac56dbe887b3bed92316ea18b9a227f8404bc8bb9d65b7a98efe1e"),
    "households": (23, 68, "01a0c64ec1dcb59c66318d4f43da88033f4af400b0aa21a623322a59c1e0e6dc"),
    "shifts": (21, 39, "597af4f554e360f4ceeda63d1998af430d7a211998cd50958ac439863aef8d7f"),
    "session": (20, 23, "28c0c95faed06f6a327b6ef1ce634bdb8105a4bb1d5ab758286aaab6325733c5"),
    "parameters": (18, 4, "eb80e98bb6dd1b03399f0d05d4b38b6bb9dbe54423e736293a0ee5fc30ff4fd5"),
    "services": (19, 20, "fdbc2f1b69f671561c43d6c9701abf24535d10fbb7088265f87e1780d0a86b27"),
    "practice": (22, 23, "4b75c8495954faa3af5742303450c4067ca6e2c66f85d788b943d922270247b1"),
    "authored": (17, 75, "2ff66cdcccf5562a216e5b5aa998a4d53a769f815cd95962560ac0b3b53e2116"),
    "futures": (16, 5, "534f09a12425ad8af3942266755c1add15bc032f126db17ba67ad506f511a257"),
    "stories": (14, 3, "e72d392afb779ea934285e1a812382909ce8262245bd914d6ad5df63af6d57e5"),
    "delegation": (13, 13, "e82b358481deb0b10e2cc2b3fcbd4724b47d153925e8142fc3f46da7127debf1"),
    "rumors": (12, 13, "0c98f610e96c068ff77b2d353f0edfb7c7381eba2f38cb56fb74c862910ab087"),
    "prices": (9, 9, "65bdd204f36811bd93c4b4d8714cde34bec3459e1eae1ad3f7a75dbe077141f5"),
    "loans": (11, 3, "9594a5ded93bacb28c35b6893c6a9d0cf8267ccc240b0192633d9d664f499f73"),
    "staging": (15, 3, "99e829d79c7c357e8ca8a3ff81166aabf02150d05aec98afc29d25446601b20f"),
    "pickup": (8, 52, "b07d8f0b5d692bb0bd5e588c75df63183145e6325d0072ff4bef4311a07a67f6"),
    "turns": (10, 87, "db2ee907efccc49fc9cb60bacbac7b6504153a38c9b1ff473e2f15fee81cfc90"),
    "goals": (7, 54, "8e5c29012f298143f4ded724c0e8a718c249da4fd5da11936044a89107221373"),
    "appraisal": (6, 89, "d8d46fe3cdd1be613625580a8600bcd67e74fa20e94fec17c0dce4032f17a0fc"),
    "recall": (5, 110, "5d6d3bcd6c289cc3107741c33d69375e7e302b479c651be4d3f93c6a4dba6d07"),
    "routines": (4, 23, "1377d806f09edaf725009c35f6f7ee3756e001fb892d0b5819947cd6e5e86984"),
    "listeners": (3, 204, "f45d9b09a7e44768bf987547c3d546a4b4cf5adec23a336b920a81d77323aa2f"),
    "biography": (2, 86, "0588d108df9d71bae8af6b015c7a6b2ea36ecfd27e21b131fb97e55dedc2b195"),
    "agenda": (1, 32, "f480523135221c21cd64dd061ca88471d66bba341ed180b2f2bfc98601bf4ccd"),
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
