"""Build reviewed Metal libraries from the project's Rust kernels on macOS."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from history_bridge import SPECIAL
from society_bridge import PROGRAMS
from village_bridge import NAMES as VILLAGE
from bridge import SOURCES, digest, lower, stage, verified

RUST = ["rustup", "run", "1.100.1", "rustc"]
RUST_VERSION = "rustc 1.100.1 (20ddd0171 2026-11-25)"
METAL_VERSION = "Apple metal version 32023.921 (metalfe-32023.921.6)"
TARGET = "applegpu_g13g-apple-macosx27.2"
FINGERPRINTS = {
    "quality": "d5b52987640d941808ca5fb048e0d85e8e9ec3c8885c931d7a54235fe1a3cd18",
    "bulletins": "c65df6991cdf835287331c74c075d357a997230c6bf984c9f519e2d5de065079",
    "repair": "35000f779232b26cf327baa53dd4b4d6c4a1d2c124b74bf2c9091ddaac65ff66",
    "households": "9967a6f28c17f37c8eb95787c5b7af9b5951562c310dfd905454c27061b74fa3",
    "shifts": "25327850a026dbd19ae236087b4ec76c6532bb8702825fd0effd3670884439c1",
    "session": "e3c4a4a8b2f7838f6f4b758ccf5e49f44b126524a7be752efb8a6032d0f763f2",
    "parameters": "eb110fcf77cb6277ab4867b7b4b3357ac0b6e289d55f89a25b1c298a81f5402a",
    "services": "b72147273ecd00c0fe3e45e1234b0749c4e46eeeac7b132ae96738acff375c3a",
    "practice": "79f0e087f19b59b04f86d9b8385f0d97d2f31a66e7f17133aa9ac69e2e9386d7",
    "authored": "5a98d0b3dcd301717b742d99ff95ca12b1943317595808f968645feccf9f94d7",
    "futures": "16936e3567981b7ea5cbf7322bd3f94575841fb8248fc06901712f64dc75a971",
    "stories": "398d14a454bb482cc6bb01581c58ed272640775626fc0093ae3357a566a3d003",
    "delegation": "7c1746d1fd837a443499f2b1be96375f1dc968ce05982472fe439f8f8e448648",
    "rumors": "04ce2923772e781fa03d4d42296ff6d02d46c8a465cf3316d7097a7b1d01e922",
    "prices": "70dea9b29610778ad2d4f450e75aa4a21ddac350dd296111e1e21ec443874ba5",
    "loans": "4cb160471c48b23d21be99f1a6a236930cafcc0802baba8f110a1ddf3c3b44bb",
    "staging": "76457f1e38bd05345cf5ba932f738bc7247b07336d98900a26e8085a2cfc5776",
    "pickup": "98c95f995fddab386cf388330671cdc752a5b5e08bf329215e8e5b88477238f2",
    "turns": "fbbc4d9c331e182ef56dca7e12161bfc707a87d926e93ffabacebf47da1bd948",
    "goals": "1baa2d3648d173f1d894d2725fc3187d1dd444610bf10631cdf2f783ea2a8c97",
    "appraisal": "cf5b44079ae1238bef65cddad3b75cbae9fea69222d4cc89b319c12d785d7dee",
    "recall": "7cc81bc38e920ea96a6029cdcacc44a1d2adc72a896c31e14a3aff575ac45425",
    "routines": "3c5a92673adf961a4ddbf5d59aa91677c8862b238dc6c89053fa6c690c8bac50",
    "listeners": "ea186d462f58b8f771f167f4a36f9c6e2bcea4f342e1961adb6806677e1401f7",
    "biography": "39f06d0180b463642727e7075f75c7c74372df615eb19ca6eebb22c43f9674d6",
    "agenda": "875c49d9f2983b3c3be4f105bc3c6404d1163b2f9aea50833ab6fcdcc6ffda24",
    "village": "ccf04f7e8452e0ae2a4a06f2c1544828481b6380e515103dd942843cd0c8ba5b",
    "advance": "a187c0e49a839d51c121a871202208206eff30c5ae98475ac1412569f1e66924",
    "dispatch": "072bc27951ed099b1625d9573ff2547b13e73039c8861a9d765c90c06ac6340c",
    "memory": "3eed79057fbdae97c1b14f81822ea19485f4e9eebf1719601a4b877ed202915c",
    "draws": "452ebd643948d972fb95ba90f976e4a7ca5effd81b78d8e44cb806c4ddd16cae",
    "geography": "6d9d64df5f647c9eb2910fe75d910ab1f10e3c72b21fe1ec691c0997a6a09838",
    "resident": "b9a7f5e2870674a20c223a2422b79301fa74d185335c5cd4e7a66d101e5a5eac",
    "planning": "2103000244efda196c3e72437b50a0461054f4e28b1f6e9cd9bf302759511eb7",
    "production": "691552a6fcd4398e5df9f95816a4d23b2620899ce42bd0d3c668e4aef877b29e",
    "encounter": "8a486f517f31fc947bdb0ec94b05cc1b2d24f160c0d5c5e3fc70764253bb5307",
    "trade": "e1d772aa57032178f8aa0dcf088aa4695d4ad291d1d2191d05b1d2155076dd5b",
    "history": "730f15d31a446c2cdacbb5be5c2f0bec745931c92e981c2aa4b6529af6e15693",
}

LIBRARIES = {
    "quality": "6820a3c94c9c87773bc893867f24bc3fd3a8eec8d80ffeb16a271a92df8ee0b7",
    "bulletins": "0cacbcbad6dcf18c8b894a8a16efcf402922a2673e5d324360ba9a92e0fcae64",
    "repair": "e9681996e6928c59a520a47e9b41bd5dbfe43166402a0e7c3521757c0b7c8c7a",
    "households": "04873fbaa23814effc4b1c6c7833e03646cfb73ee0c76be36404a3526c032532",
    "shifts": "a6670d699e0e79a5c9d282d706f49b04a6bf834e7738c0d9c669ff37d613d8cb",
    "session": "e4de96c30aad809b22c671331feb59d7ba460597a1486bff6f3536f9a02723c1",
    "parameters": "3c028bb57f02ebaa726603d60ff1b33fa0a9c0c29ab0f605940e0db490bb70da",
    "services": "b9af32c114ac6ef2c1891b502c96c49d381dae6e0365bc7079e73a0a7e4c3212",
    "practice": "96330f766253e1ce87ccd2f04869e314ce8697aa94059ddee70d59a641a448d7",
    "authored": "8e295dca962eb802e5578abf4a2f029ef80eba0c7edf20c75df9cf12d2294f38",
    "futures": "c0ea31300244619c208ca3f76cd0824e59817bd9a629410fc90f01212446b487",
    "stories": "dd0c9e92e4bd32a2c2020e308714a7f5a55f7e0a2bbff1f3f3a69957a76cfaa8",
    "delegation": "91214dcf2031bcea03dbd3384b82ea8c554e08b516e65926db42cf2e95d447e1",
    "rumors": "289c96ca61830978080abfca4002a27e7bee8eb212236c5ad97f95c02d7a5bca",
    "prices": "adb27c9ccef32419e89605739446282f97ee48f4d88ee4c5ca9a5e3f1113bdaf",
    "loans": "1a96f9f5d850d83a02fecd698cb201ba69c22344595d2a712014740a421cd437",
    "staging": "e6bff5c05459e69a8ee15d8e2399b1de4fbb20d573e733020e0a18e8aebf693e",
    "pickup": "2e5664e024d319f80bfeaa9fdfab3767e558432ca9f8d75fd6d98f6c50a90991",
    "turns": "3fe18edab85c1a69b493c3bda58a8b12cdae3323fb6bf25b275c69f255a9522b",
    "goals": "a35d2070d2859fdee4d0a364df9e2522505ba465815709f6131b3d100fde88aa",
    "appraisal": "f70f4d3c1c118ba8ae71541399c8113cade059ac9f7adf4312f55f982e37e567",
    "recall": "54e51ac89ca025eeb4ac71182883310c2d2e9a7dc82e821daa2a7f398bafb40b",
    "routines": "0705bcbe0d1b1b3a7634b998a83646d8eea6c81dfcfa2db3526bac220ae21553",
    "listeners": "d0cab9475eb08adca0888bf62b532c4fa70c666848c299c253a377562a58f5af",
    "biography": "1cc8cde53e92b32ac0876de1ecbf0a4083256724d7cde69edec079f035c05e39",
    "agenda": "856d15d0f280ab93b8b041adb37c001f550e41c332d1baf782569a3294f75af7",
    "village": "9b2ea42e27c01f49c550b6e749c2bdc56af3db613d09c867dcd7725af3967d46",
    "advance": "eb280ff86a9495c93afb7979947bac5ffd2e446d2009305eab60e2f1e7ed9bbf",
    "dispatch": "0ced53a469a6602dd5d33b009fbb460b055742694069f41c47d4101a3be23c05",
    "memory": "3d6568edd68c33e016f0b2f84509ddccb18f428e0b2168c1664f6216f898e50e",
    "draws": "62fc22ac3b138538a9abdef4e9ebd671c7d6389ae25316402c8e88a0356616b6",
    "geography": "2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e",
    "resident": "79ab2c1345a227c75358f39534de1d7d16d06cd480880b53362b80d56d00e23e",
    "planning": "8d86800ed0ebd924cef68760e37abd92fb2c25dc97dd438d17da2a827f7cc6fc",
    "production": "d7812e70c62fe083d6f248615a196f1e88e2146e2ec6bc69ea14233b18013141",
    "encounter": "b95ad60c675a855b5765b1327778627cd9419d5f5c5c3d529a6a002aebd5c024",
    "trade": "9c068a9eb630b216f3e68cdaab74fb4b1571c571c6d1d564427add685b7d42b8",
    "history": "c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9",
}


def library_digest(name, data):
    actual = digest(data)
    if actual != LIBRARIES[name]:
        raise ValueError(f"identidade divergente em {name}.metallib ({actual})")
    return actual


def run(path, *command):
    result = subprocess.run(command, cwd=path, text=True, capture_output=True, timeout=90)
    if "exceeds supported limit" in result.stderr:
        raise ValueError(f"limite do compilador Metal excedido ({result.stderr.strip()})")
    if result.stderr:
        sys.stderr.write(result.stderr)
    result.check_returncode()
    return result.stdout.strip()


def check_tools(path):
    if run(path, *RUST, "-V") != RUST_VERSION:
        raise ValueError("versão de rustc incompatível")
    if run(path, "xcrun", "metal", "--version").partition("\n")[0] != METAL_VERSION:
        raise ValueError("versão de Metal incompatível")


def rust(path, name):
    feature = "village" if name in VILLAGE else name
    if name in SPECIAL:
        feature = "history"
    extra = ["-Coverflow-checks=on"] if name in PROGRAMS else []
    if feature in ("history", "village"):
        extra = ["--cfg", f'feature="{feature}"', "-Coverflow-checks=on"]
    run(path, *RUST, "--edition=2024", "-Cpanic=abort", "-Copt-level=3",
        "--emit=llvm-ir", "--crate-type=lib", *extra, name + ".rs")
    data = (path / (name + ".ll")).read_bytes()
    return verified(data, FINGERPRINTS[name], name + ".ll")


def validate(path, name, entry):
    output = run(path, "xcrun", "metal-nm", name + ".air")
    imports = ["U", "air.wg.barrier"] if name in VILLAGE else []
    if output.split() != [*imports, "----------------", "T", entry]:
        raise ValueError("exportações AIR divergentes")
    run(path, "xcrun", "metal-validate", "--app-store", name + ".metallib")
    # Check the native compiler as well. This offline operation submits no work.
    pipeline = {"compute_function": f"file:{name}.metallib#{entry}"}
    script = {"pipelines": {"compute_pipelines": [pipeline]}}
    (path / "check.mtlp-json").write_text(json.dumps(script))
    run(path, "xcrun", "metal-tt", "-target", TARGET, "-L", ".",
        "-o", name + ".gpu", "check.mtlp-json")


def compile_one(path, name, abi):
    entry = "hc_history_v1" if name in SPECIAL else f"hc_{name}_v1"
    if name in PROGRAMS:
        entry = "hc_society_v1"
    text = lower(rust(path, name), entry, abi, name)
    (path / "air.ll").write_text(text)
    run(path, "xcrun", "metal-as", "air.ll", "-o", name + ".air")
    run(path, "xcrun", "metallib", name + ".air", "-o", name + ".metallib")
    validate(path, name, entry)
    return {
        "entry": entry, "llvm": FINGERPRINTS[name], "air_input": digest(text.encode()),
        "library": library_digest(name, (path / (name + ".metallib")).read_bytes()),
    }


def publish(path, output, kernels):
    manifest = {"rustc": RUST_VERSION, "metal": METAL_VERSION,
                "target": TARGET, "sources": SOURCES, "kernels": kernels}
    data = json.dumps(manifest, sort_keys=True, indent=2) + "\n"
    (path / "manifest.json").write_text(data)
    files = [name + ".metallib" for name in kernels]
    # Hard links fail on collisions. Publish the success marker last.
    for name in files + ["manifest.json"]:
        os.link(path / name, output / name)


def build(output):
    output.mkdir(parents=True, exist_ok=True)
    if any(output.iterdir()):
        raise ValueError("o diretório de saída precisa estar vazio")
    with tempfile.TemporaryDirectory(dir=output) as directory:
        path = Path(directory)
        check_tools(path)
        abi = stage(path)
        kernels = {name: compile_one(path, name, abi) for name in FINGERPRINTS}
        publish(path, output, kernels)


if __name__ == "__main__":
    try:
        if len(sys.argv) != 2:
            raise ValueError("esperado um diretório de saída")
        build(Path(sys.argv[1]).resolve())
    except (ValueError, OSError, subprocess.SubprocessError, IndexError) as exc:
        print(f"Erro: {exc} — Solução: confira as ferramentas e a saída de "
              "python3 kernels/metal/build.py DIRETÓRIO_VAZIO", file=sys.stderr)
        sys.exit(1)
