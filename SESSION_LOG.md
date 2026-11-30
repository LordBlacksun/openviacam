# OpenViacam: session log

*Newest entry at top. Each entry has a date and time from the shell, and a signature.
Do not change or delete old entries: a correction is a new entry. If this log and the
project board do not agree, the board is correct.*

## 2026-11-30T09:25:55+01:00 — start of the fork, step A1, and the project documents

**Context.** This is the first entry. The work of 2026-11-30 before this entry had no
log, so this entry records it from git, the documents and the project board. The last
part (the project documents) is the work of this session.

**Done.**
- A survey of the original code (upstream `cmauri/eviacam`, commit `a4032ed`): what
  the program is, its problems, and a plan. The survey is kept outside the repository.
- The maintainer's decisions D1 to D6: purpose (for other people who need a head
  mouse), name (OpenViacam), two parts (Part A in C++, Part B in Rust), licence
  (GPL-3.0-or-later), private first, and the branches.
- The repository `LordBlacksun/openviacam` (private), with `master` = upstream,
  `main` (`b2b297f`: README, contributing guide, security policy, templates, plan
  documents) and `develop`. Branch rulesets on `main`, `develop` and `master`; only
  the Admin role can bypass them.
- Step A1 (`5b5007b`): a CMake and vcpkg build for Windows x64, with OpenCV 4.14.0 and
  wxWidgets 3.3.3, static, one 11.3 MB `eviacam.exe` with no DLLs. Four small source
  changes for current compilers, each in `docs/fork/CHANGES.md`. D7 records the build
  and the exception to the latest-stable rule (no OpenCV 5 port in vcpkg yet).
- Pull request #1 (draft) took A1 to `develop`. The maintainer said to merge it, and
  `develop` moved to `5b5007b` by fast-forward.
- The maintainer ran `eviacam.exe` and moved the pointer with his webcam: "I can
  confirm it works". He did not see how to click.
- The maintainer's two new rules became decisions: D8 (pull requests are for outside
  contributors; his own work goes into `develop` on his word) and D9 (simple documents
  in Simplified Technical English).
- New files: `CLAUDE.md` (instructions for AI assistants) and this log. `PLAN.md` now
  shows A1 as done. `CHANGES.md` lists these files.

**Verified.**
- `git log`: `develop` = `origin/develop` = `5b5007b`; `main` = `b2b297f`;
  `master` = `a4032ed` (upstream).
- `gh pr view 1 -R LordBlacksun/openviacam`: state MERGED, base `develop`, head
  `claude/a1-cmake`.
- The A1 test with a real webcam was done by the maintainer, not by an AI assistant.

**Findings from the first run.**
- The camera position was not good for real use.
- The dwell click (keep the pointer still to click) and the click bar were not
  obvious. The first-run wizard must explain them, also for a carer or a therapist.

### State

Private repository `LordBlacksun/openviacam`, GPL-3.0-or-later.
`develop` holds step A1 (`5b5007b`), built and tested by the maintainer with a real
webcam. This entry, `CLAUDE.md`, D8, D9 and the A1 status are in one commit on top of
`5b5007b`. At the maintainer's word, `develop` moved to it by fast-forward and was
pushed at close; the local work branch `claude/estate-docs` is deleted. `main` is `b2b297f`; `master` is upstream `a4032ed`. The remote branch
`claude/a1-cmake` still exists; the local one is deleted. There is no CI yet. The
repository can become public after a check for private content and the maintainer's
word (D5).

### Brief

OpenViacam, the private continuation of the dormant webcam head mouse Enable Viacam,
builds and runs again on Windows x64: the maintainer moved the pointer with his webcam
on 2026-11-30, and step A1 is in `develop`. He did not see how to click, so the first
run must explain the dwell click better. The repository now has its project
documents. Next: CI (A2), then remove the plain-HTTP update check (A3).

### Next (open ends)

- A2: CI on GitHub Actions for the Windows build.
- A3: remove the plain-HTTP update check, or move it to HTTPS and GitHub Releases.
- A4: the camera list (stable device IDs, virtual cameras). A5: installer, first
  public release.
- Make the dwell click clear on the first run.
- Going public (D5): a check for private content, then the maintainer's word.
- The remote branch `claude/a1-cmake`: delete or keep, on the maintainer's word.
- A short note to the original author that the fork exists: only on the
  maintainer's word.

slug: viacam
hash: the commit that adds this entry (on top of 5b5007b)
signed: Claude Opus 5.5 (closer)
