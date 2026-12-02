# CLAUDE.md: OpenViacam

Instructions for AI assistants that work in this repository. Write in ASD-STE100
Simplified Technical English. Keep all documents very simple.

## What this project is

OpenViacam is a continuation of Enable Viacam (eViacam), a free head mouse by
Cesar Mauri (CREA Software Systems). eViacam moves the pointer when you move your
head, with a standard webcam. The original project is dormant since 2022.

OpenViacam is for other people who need a head mouse. The maintainer does not use
it himself. Read these files first:

| File | What it holds |
|---|---|
| `docs/fork/PLAN.md` | The steps: Part A (preserve the C++ program), Part B (new software in Rust). |
| `docs/fork/DECISIONS.md` | Each decision, with its date and reasons. |
| `docs/fork/CHANGES.md` | Each change to the original code (the GPL requires this list). |
| `docs/fork/CREDITS.md` | The people and the software that OpenViacam uses, with licences. |
| `SESSION_LOG.md` | What each work session did. The newest entry is at the top. |
| `.github/README.md`, `.github/CONTRIBUTING.md` | The public pages. |

## Who decides

The maintainer (GitHub: LordBlacksun) directs the work and makes every decision.
AI assistants write the code. Before each commit, show the maintainer the full
commit message, and commit only after he says yes. Merges, pushes and deletions
also need his word.

## Branches

- `master`: the original eViacam code from upstream (`cmauri/eviacam`). Never change it.
- `develop`: the integration branch.
- `main`: releases only, and the default branch on GitHub since R1 (D13 ended
  2026-12-02). `develop` goes into `main` at a release.
- Your own work goes on a branch named `claude/<task>`, made from `develop`. When
  the maintainer says so, it goes into `develop` by fast-forward. Do not open a
  pull request for your own work: pull requests are for outside contributors (D8).

## Rules for the code

1. **Keep the licence and the credit.** GPL-3.0-or-later. Never remove an original
   copyright line or the credit to Cesar Mauri and APPC.
2. **List every change to an original file** in `docs/fork/CHANGES.md`, with the
   date, in the same commit. New files get one line too.
3. **Part A changes as little as possible.** It makes the original program build
   and install again. New features go to Part B.
4. **Latest stable versions.** Look up each version from its source at the time of
   the work, never from memory. If you cannot use the latest stable version, write
   the exception in `DECISIONS.md` with the condition that ends it (see D7).
5. **Do not say that a change works until it is tested.** A build that ends with no
   errors is not a test. Only the maintainer can test with a real webcam. Write
   "built, not tested" until he does.
6. **No private content** in any tracked file: no real names, no private paths, no
   secrets. The repository is public. (Public credit to authors, contributors and
   sources, as in `docs/fork/CREDITS.md`, is not private content.)

## Build on Windows x64

Open a Developer PowerShell for Visual Studio 2026. The environment variable
`VCPKG_ROOT` must point to a vcpkg folder (Visual Studio has one). Then:

```
cmake --preset windows-x64-release
cmake --build --preset windows-x64-release
```

The result is `out/build/windows-x64-release/eviacam.exe`, with its data files
next to it. The first build compiles OpenCV and wxWidgets, so it takes a long time.

## Build on Linux

The Linux build is the original Autotools build, with the fixes of step A8.
`.github/workflows/build-linux.yml` lists the packages for Ubuntu. Then:

```
./autogen.sh
./configure
make
```

`autogen.sh` runs `autopoint`, which writes the gettext files of the version in
`configure.ac` (`AM_GNU_GETTEXT_VERSION`). They are the same as the files in Git,
so the build changes no tracked file.

## Session log

At the end of each work session, add an entry at the top of `SESSION_LOG.md`.
Get the date and time from the shell, never from memory. Do not change old entries.
