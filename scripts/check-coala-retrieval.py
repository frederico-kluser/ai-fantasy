"""Sincroniza o catálogo desta árvore e confere as consultas pelo CLI local."""

import json
import os
from pathlib import Path
import subprocess
import sys
import unittest


ROOT = Path(__file__).resolve().parents[1]
COALA = ROOT / ".agents/ai-fantasy-coala-agent-skill/scripts/coala.py"
BUDGET = 800
ROADMAP = "ROADMAP.md"
DECISION = "docs/architecture/adr/0097-living-society.md"
GUIDE = "docs/engineering/society-dag.md"
AUTHORED = "docs/architecture/adr/0101-authored-worlds.md"
CURRENT = {ROADMAP, DECISION, GUIDE, AUTHORED}
NATIVE = "docs/planning/archive/ROADMAP-native.md"
LEGACY = "docs/planning/archive/ROADMAP-legacy.md"
ARCHIVE = {NATIVE, LEGACY}


def coala(*args):
    env = os.environ.copy()
    env.pop("COALA_DB", None)
    result = subprocess.check_output(
        [sys.executable, str(COALA), *args, "--json"], cwd=ROOT, env=env
    )
    return json.loads(result)


class Retrieval(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        coala("sync")

    def recall(self, *args):
        result = coala(
            "recall", *args, "--phase", "analyze", "--budget", str(BUDGET), "--no-sync"
        )
        self.assertLessEqual(max(result["used_tokens"], result["text_tokens"]), BUDGET)
        return result["pointers"]

    def check_document(self, query, tag, expected, allowed, title=None):
        docs = self.recall(query, "--kind", "doc", "--tags", tag)["docs"]
        self.assertIn(expected, [doc["source"] for doc in docs[:3]])
        self.assertLessEqual({doc["source"] for doc in docs}, allowed)
        if title:
            self.assertIn((expected, title), [(d["source"], d["title"]) for d in docs[:3]])

    def test_given_version_when_cleaning_then_find_the_release_procedure(self):
        manual = "docs/engineering/version-evidence.md"
        self.check_document("limpeza temporários versões commit Markdown", "limpeza", manual, {manual})

    def test_given_current_when_roadmap_then_active_plan(self):
        self.check_document("roadmap sociedade", "vigente", ROADMAP, CURRENT)

    def test_given_current_when_blocked_then_game_contract(self):
        self.check_document("fome porta bloqueada", "vigente", DECISION, CURRENT)

    def test_given_current_when_dependencies_then_dag_guide(self):
        self.check_document("DAG dependências", "vigente", GUIDE, CURRENT)

    def test_given_current_when_campaigns_then_village_plan(self):
        self.check_document("VIV-08 campanha anual", "vigente", GUIDE, CURRENT, "VIV-08")

    def test_given_current_when_futures_then_contracts(self):
        self.check_document("FUT-12 origem reconhecida", "vigente", GUIDE, CURRENT, "FUT-12")

    def test_given_current_when_storage_then_retention_contract(self):
        self.check_document("histórico limite de disco", "vigente", AUTHORED, CURRENT)

    def test_given_current_when_competition_then_service_market(self):
        self.check_document("OFC-02 especialização demanda", "vigente", GUIDE, CURRENT, "OFC-02")

    def test_given_current_when_calibration_then_controlled_trial(self):
        self.check_document("CAL-03 modo livre", "vigente", GUIDE, CURRENT, "CAL-03")

    def test_given_archive_when_transfers_then_native_plan(self):
        self.check_document("VRM-04 transferências", "acervo", NATIVE, ARCHIVE)

    def test_given_archive_when_prototype_then_legacy_plan(self):
        self.check_document("125 tarefas", "acervo", LEGACY, ARCHIVE)

    def test_given_code_when_local_gpu_then_rust_definition(self):
        code = self.recall("--symbol", "LocalGpu", "--kind", "code")["code"]
        symbols = {
            (entry["path"], symbol["name"], symbol["kind"])
            for entry in code for symbol in entry["symbols"]
        }
        self.assertIn(("crates/engine/src/local.rs", "LocalGpu", "struct"), symbols)


if __name__ == "__main__":
    unittest.main(verbosity=2)
