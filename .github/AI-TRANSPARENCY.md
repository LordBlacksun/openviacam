# AI transparency

OpenViacam is made with the help of AI. This page tells you how, so that you
can decide how much to trust the program.

## Who does what

- **The maintainer** ([LordBlacksun](https://github.com/LordBlacksun)) directs
  the work and makes each decision ([DECISIONS.md](../docs/fork/DECISIONS.md)).
  He reads each commit message before the commit, and the commit occurs only
  after he says yes. He tests the program with a real webcam
  ([TEST-T3.md](../docs/fork/TEST-T3.md)).
- **AI assistants** (Claude, by Anthropic) write the code and the documents of
  OpenViacam, under the maintainer's direction. The models are Claude Opus 5.5
  (all the work), Claude Sonnet 5.5 (reviews and fixes) and Claude Fable 5.2 (a
  list of feature ideas, no code).
- **The original program**, Enable Viacam, is the work of César Mauri Loba and
  its contributors and translators. They wrote it before 2022, without these
  tools. Its full history is on the branch `master`.

## What AI did for release 2.2.0

- **Every commit names the AI.** All 46 commits of OpenViacam up to release
  2.2.0 (2026-11-30 to 2026-12-02) have a `Co-Authored-By` line that names the
  model: Claude Opus 5.5 in all 46, and Claude Sonnet 5.5 in 7.
- **Code:** the Windows x64 build with current libraries, the installer, the
  update check, and the fixes in [CHANGES.md](../docs/fork/CHANGES.md).
- **Reviews:** before the release, AI agents read the changed code to find
  faults. Then the main AI checked each finding against the code before a fix,
  and rejected the findings that were wrong.
- **Translations:** the nine new texts have a machine draft by AI in each
  language. Each draft is marked "fuzzy", so the program does not show it: you
  see English until a person checks the draft. All other translations are from
  the original human translators.
- **Documents:** the README, the release page and the files in `docs/fork/`.

## What AI did not do

- **There is no AI in the program.** The program sends nothing to an AI
  service. The camera picture stays on your computer. The only network request
  of the program is the update check, and it is off until you turn it on.
- **AI did not test the program with a webcam.** Only the maintainer did. When
  a change is not tested by a person yet, the documents say "built, not tested".
- **AI made no decision.** Each decision in [DECISIONS.md](../docs/fork/DECISIONS.md)
  is the maintainer's.

## How to check this yourself

- `git log` shows the `Co-Authored-By` lines. In two commits (`bf138ce` and
  `66c1f67`) these lines have no empty line before them, so
  `git interpret-trailers` does not find them, but they are in the message.
- [CHANGES.md](../docs/fork/CHANGES.md) lists each change to the original code,
  as the GPL requires.
- [CLAUDE.md](../CLAUDE.md) holds the rules that the AI assistants follow in
  this repository.

## Why we tell you

People who use a head mouse depend on it. You have the right to know how it is
made. An AI can make a mistake that looks correct. For this reason each change
is checked against the code, and the maintainer tests the program before a
release. If you find a problem, please
[open an issue](https://github.com/LordBlacksun/openviacam/issues).
