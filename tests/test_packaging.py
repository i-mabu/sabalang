# 📌 インストーラー・パッケージ定義生成のテスト
"""install.sh / install.ps1 / generate_package_manifests.py を検証する。"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT_DIR = ROOT / "scripts"
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from generate_package_manifests import (  # noqa: E402
    ASSETS_MAP,
    generate_manifests,
)


class PackagingTest(unittest.TestCase):
    # 💡 インストーラー2本が存在し、SHA256検証・Go/Rust切替・PATH設定を備える
    def test_installers_cover_required_features(self) -> None:
        install_sh = (ROOT / "install.sh").read_text(encoding="utf-8")
        for needle in (
            "SHA256SUMS",
            "--runtime",
            "saba-rust-",
            "--no-modify-path",
            "--dry-run",
            "PATH",
            "self-update --check",
        ):
            self.assertIn(needle, install_sh)

        install_ps1 = (ROOT / "install.ps1").read_text(encoding="utf-8")
        for needle in (
            "SHA256SUMS",
            "-Runtime",
            "saba-rust-windows-amd64.exe",
            "-NoModifyPath",
            "-DryRun",
            "Get-FileHash",
            "self-update --check",
        ):
            self.assertIn(needle, install_ps1)

        # 💡 POSIX sh 構文チェック
        result = subprocess.run(
            ["sh", "-n", str(ROOT / "install.sh")],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 0, result.stderr)

    # 💡 SHA256SUMS から 4 つのマニフェストが正しく生成される
    def test_generate_package_manifests(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            sums_lines = []
            expected_hashes: dict[str, str] = {}
            for idx, (key, asset) in enumerate(ASSETS_MAP.items()):
                digest = f"{idx + 1:x}" * 64
                expected_hashes[key] = digest
                sums_lines.append(f"{digest}  {asset}")
            sums_path = tmp_path / "SHA256SUMS"
            sums_path.write_text(
                "\n".join(sums_lines) + "\n", encoding="utf-8"
            )
            out_dir = tmp_path / "manifests"
            written = generate_manifests("v1.2.3", sums_path, out_dir)
            names = sorted(p.name for p in written)
            self.assertEqual(
                names,
                ["saba-rust.json", "saba-rust.rb", "saba.json", "saba.rb"],
            )

            go_rb = (out_dir / "saba.rb").read_text(encoding="utf-8")
            self.assertIn('version "1.2.3"', go_rb)
            self.assertIn(expected_hashes["SHA256_DARWIN_ARM64"], go_rb)
            self.assertNotIn("{{", go_rb)

            rust_json = json.loads(
                (out_dir / "saba-rust.json").read_text(encoding="utf-8")
            )
            self.assertEqual(rust_json["version"], "1.2.3")
            self.assertEqual(
                rust_json["architecture"]["64bit"]["hash"],
                expected_hashes["SHA256_RUST_WINDOWS_AMD64"],
            )

            # 💡 ハッシュ欠落時は失敗する
            incomplete = tmp_path / "SHA256SUMS.bad"
            incomplete.write_text(
                f"{'a' * 64}  saba-linux-amd64\n", encoding="utf-8"
            )
            with self.assertRaises(ValueError):
                generate_manifests("v1.2.3", incomplete, tmp_path / "bad")

    # 💡 release.yml と MANIFEST.in が連携している
    def test_release_workflow_and_manifest_integration(self) -> None:
        release = (ROOT / ".github/workflows/release.yml").read_text(
            encoding="utf-8"
        )
        self.assertIn("generate_package_manifests.py", release)
        self.assertIn("dist/manifests/saba*.rb", release)
        self.assertIn("dist/manifests/saba*.json", release)
        manifest = (ROOT / "MANIFEST.in").read_text(encoding="utf-8")
        self.assertIn("install.sh", manifest)
        self.assertIn("install.ps1", manifest)
        self.assertIn("graft packaging", manifest)

    # 💡 release.yml のタグ版数検査スクリプトが import 漏れなく動作すること
    def test_release_version_check_script_runs(self) -> None:
        import os
        import re
        import textwrap
        import sabalang

        release = (ROOT / ".github/workflows/release.yml").read_text(
            encoding="utf-8"
        )
        match = re.search(
            r"name: Check version matches tag.*?python - <<'PY'\n(.*?)\n\s+PY",
            release,
            re.S,
        )
        self.assertIsNotNone(match, "version check script not found")
        script = textwrap.dedent(match.group(1))

        env_ok = {**os.environ, "TAG": f"v{sabalang.__version__}"}
        res_ok = subprocess.run(
            [sys.executable, "-c", script],
            cwd=ROOT,
            env=env_ok,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        self.assertEqual(res_ok.returncode, 0, res_ok.stderr)
        self.assertIn(f"version ok: v{sabalang.__version__}", res_ok.stdout)

        env_bad = {**os.environ, "TAG": "v0.0.0"}
        res_bad = subprocess.run(
            [sys.executable, "-c", script],
            cwd=ROOT,
            env=env_bad,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        self.assertNotEqual(res_bad.returncode, 0)

    # 💡 release.yml のリリースノート生成が現行バージョンの非空節を抽出できること
    def test_release_notes_generation_script_runs(self) -> None:
        import os
        import re
        import textwrap
        import sabalang

        release = (ROOT / ".github/workflows/release.yml").read_text(
            encoding="utf-8"
        )
        match = re.search(
            r"name: Generate release notes.*?python - <<'PY'\n(.*?)\n\s+PY",
            release,
            re.S,
        )
        self.assertIsNotNone(match, "release notes script not found")
        script = textwrap.dedent(match.group(1))
        changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            (tmp_path / "CHANGELOG.md").write_text(changelog, encoding="utf-8")
            env_ok = {**os.environ, "TAG": f"v{sabalang.__version__}"}
            res_ok = subprocess.run(
                [sys.executable, "-c", script],
                cwd=tmp_path,
                env=env_ok,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                check=False,
            )
            self.assertEqual(res_ok.returncode, 0, res_ok.stderr)
            notes = (tmp_path / "release-notes.md").read_text(encoding="utf-8")
            general = re.search(
                r"### General\n\n(.*?)\n\n### Verification", notes, re.S
            )
            self.assertIsNotNone(general, notes)
            self.assertTrue(general.group(1).strip(), notes)

            # 💡 存在しないタグは失敗すること
            env_bad = {**os.environ, "TAG": "v0.0.0"}
            res_bad = subprocess.run(
                [sys.executable, "-c", script],
                cwd=tmp_path,
                env=env_bad,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                check=False,
            )
            self.assertNotEqual(res_bad.returncode, 0)

            # 💡 空の節しかない場合も失敗すること
            (tmp_path / "CHANGELOG.md").write_text(
                f"## [Unreleased]\n\n## [{sabalang.__version__}] - 2027-01-01\n\n## [0.0.1]\n- old\n",
                encoding="utf-8",
            )
            res_empty = subprocess.run(
                [sys.executable, "-c", script],
                cwd=tmp_path,
                env=env_ok,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                check=False,
            )
            self.assertNotEqual(res_empty.returncode, 0)


if __name__ == "__main__":
    unittest.main()
