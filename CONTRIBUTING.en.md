# Contributing

![SabaLang illustration: mackerel with a speech bubble, audio waveform, and shield](assets/sabalang-docs.jpg)

[日本語](CONTRIBUTING.md) | [English](CONTRIBUTING.en.md)

## Development

```bash
python3 scripts/dev.py setup
python3 scripts/dev.py check
```

`scripts/dev.py` is the shared entry point on Windows, macOS, and
Linux (`setup`, `test`, `examples`, `vscode`, `check`). On Windows,
use `py scripts/dev.py check` instead of `python3`. The manual
equivalent is:

```bash
python -m venv .venv
.venv/bin/pip install -e ".[discord,image]" -c requirements.lock.txt
.venv/bin/python -m unittest discover -s tests
.venv/bin/saba test examples
```

On Windows, use `.venv/Scripts/python.exe` and
`.venv/Scripts/saba.exe` in place of the `.venv/bin/` paths.

The VS Code extension lives in the separate repository
sabalang/vscode-sabalang with no npm dependencies. Run `npm test`
there, and build a VSIX with `python3 scripts/package_vscode.py`.
Marketplace publication is a separate decision; do not publish
from a change.

- Install and check inside a virtualenv. In a bare environment the
  dependency check would also see tools bundled with the OS or CI
  runner (on Windows use `.venv/Scripts/` instead).

- Tests run against the fake Discord environment; never connect to
  real Discord from tests, and never use a real token in tests,
  examples, or fixtures.
- User-facing messages and error messages are in Japanese; keep that
  style when adding new ones.
- Code comments use the one-line emoji form (for example
  `# 📌 Heading`) and are written in Japanese.
- Dangerous features stay opt-in with safe defaults; do not weaken
  the safe defaults listed in the README.
- Never commit `.env` files, tokens, store databases, recordings,
  or production data.
- When behavior changes, update the README (both languages where
  applicable) and `CHANGELOG.md` in the same change.

## Updating dependencies

- Direct dependencies are pinned in `pyproject.toml` and transitive
  dependencies in `requirements.lock.txt`. Do not loosen them back
  to ranges. `discord-ext-voice-recv` is alpha-only, so it is
  pinned to the verified version.
- Updates are proposed by Dependabot pull requests (minor/patch
  grouped, major separate). Merge only when CI (tests, lock
  consistency, dependency audit) is green. For major updates, check
  the changelog and real-connection impact first.
- To update by hand, change the pins in `pyproject.toml` and
  `requirements.lock.txt` in the same change, then pass
  `scripts/check_dependencies.py --installed` with the
  virtualenv python and
  `pip-audit -r requirements.lock.txt --no-deps --disable-pip`.
  Updating only one side fails the CI consistency check.
- Audit ignores are allowed one at a time, only when no fix exists
  (or a dependency cap makes the fix unusable), with the reason
  and check date (currently Pillow 13.0.0 CVE-2026-137940 and
  PyNaCl 1.5.0 PYSEC-2026-1448 / PYSEC-2026-3002, whose fix
  1.6.2 cannot resolve against discord.py[voice]'s PyNaCl<1.6
  cap pulled in via discord-ext-voice-recv, rechecked
  2026-12-28; Dependabot also ignores pynacl >=1.6).
  Remove the ignore and bump as soon as a
  usable fix is released.
- To roll back, revert the update commit so the declaration and the
  lock return together. Never revert only one side.

## Versioning

- Semantic Versioning. Tags are GPG-signed and named `vX.Y.Z` only.
- Record changes under `## [Unreleased]` in `CHANGELOG.md`; on
  release, that section becomes `## vX.Y.Z - YYYY-MM-DD`.
- Keep every version mention (`pyproject.toml`,
  `src/sabalang/__init__.py`, README, user-agent strings, tests) in
  sync with the tag. Never tag a version whose mentions are stale.
- Releases are created from the tag by
  `.github/workflows/release.yml`, which verifies that the tag
  matches the version in `pyproject.toml` and that the CHANGELOG
  section exists, runs the tests, and attaches the wheel, sdist,
  and `SHA256SUMS`. Release notes state what is verified against
  real Discord and what is not.

## Issues and pull requests

- Create one issue per small topic. Split large work into small
  topics, open an issue for each, and link the child issues from
  the parent issue, which keeps only the overall picture.
- As work progresses, add memo comments to the issue at each
  milestone: progress, decisions and their reasons, verification
  results, and remaining work. Before closing an issue, comment
  the outcome (commits, tests/CI, anything unverified) so the
  issue alone tells the story.
- Use the issue templates (bug report / feature request / task).
  Labels: type `bug` / `enhancement` / `task` / `documentation`,
  priority `priority: high` / `priority: low`,
  state `blocked` / `needs decision`.
- Keep pull requests small and scoped to one issue; link it with
  `Closes #<number>`. Write verification results in the pull
  request and merge only with CI green.
- Commit messages are in English
  [Conventional Commits](https://www.conventionalcommits.org/)
  format and commits are GPG-signed.
- Never write secrets or personal information in issues or pull
  requests; mask them first.
