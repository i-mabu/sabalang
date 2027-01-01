# 📌 実行系共通テストデータの回帰テスト
"""runtimes/testdata の原稿・IR・期待アクション列がそろうこと。

各言語実行系との一致はCIの各ジョブで同じ期待値へdiffする。
ここではPython参照実装が正本として3点セットを再現できる
ことを固定する。
"""

import json
import unittest
from pathlib import Path

from sabalang.checker import check_program
from sabalang.ir import compile_program
from sabalang.ir_vm import IrVm
from sabalang.loader import load_program
from sabalang.numfmt import canonical_json_dumps

ROOT = Path(__file__).resolve().parent.parent
TESTDATA = ROOT / "runtimes" / "testdata"


class RuntimeTestdataTest(unittest.TestCase):
    # 💡 ケースが6件そろい、3点セットが欠けていないこと
    def test_cases_are_complete(self) -> None:
        cases = sorted(
            path.stem for path in TESTDATA.glob("*.saba"))
        self.assertEqual(cases, [
            "basic-command",
            "components",
            "control-flow",
            "expressions",
            "property-size",
            "store-schedule",
        ])
        for case in cases:
            self.assertTrue(
                (TESTDATA / f"{case}.ir.json").is_file(), case)
            self.assertTrue(
                (TESTDATA / f"{case}.actions.json").is_file(), case)

    # 💡 原稿からIRが再生成でき、dry-runが期待値と一致すること
    def test_python_reference_matches_expected_actions(self) -> None:
        for saba in sorted(TESTDATA.glob("*.saba")):
            with self.subTest(case=saba.stem):
                program = load_program(saba)
                check_program(program)
                ir = compile_program(program)
                expected_ir = (
                    TESTDATA / f"{saba.stem}.ir.json"
                ).read_text(encoding="utf-8")
                self.assertEqual(
                    json.dumps(ir, ensure_ascii=False, indent=2)
                    + "\n",
                    expected_ir)
                actions = IrVm(
                    json.loads(json.dumps(ir))).run_dry_run()
                expected_actions = (
                    TESTDATA / f"{saba.stem}.actions.json"
                ).read_text(encoding="utf-8")
                self.assertEqual(
                    canonical_json_dumps(
                        actions, separators=(",", ":")) + "\n",
                    expected_actions)


if __name__ == "__main__":
    unittest.main()
