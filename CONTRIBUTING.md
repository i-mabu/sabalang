# Contributing

[English](CONTRIBUTING.md) | [日本語](CONTRIBUTING.ja.md)

## Development

```bash
pip install -e ".[discord,image]"
python -m unittest discover -s tests
saba test examples
```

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
