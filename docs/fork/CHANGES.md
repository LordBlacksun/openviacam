# Changes from the original

The GNU GPL (version 3, section 5a) requires that a modified work says that it was
modified, and when. This file lists the changes that OpenViacam makes to the
original Enable Viacam code.

The original code is upstream commit `a4032ed` (2022-11-09), the branch `master` in
this repository.

| Date | Change | Files |
|---|---|---|
| 2026-11-30 | Added the fork's README, contributing guide, security policy, issue and pull request templates, and these plan documents. No original file changed. | `.github/README.md`, `.github/CONTRIBUTING.md`, `.github/SECURITY.md`, `.github/PULL_REQUEST_TEMPLATE.md`, `.github/ISSUE_TEMPLATE/*`, `docs/fork/*` |
| 2026-11-30 | Added a CMake and vcpkg build for Windows x64 (step A1). | `CMakeLists.txt`, `CMakePresets.json`, `vcpkg.json`, `cmake/config.h.in` (new) |
| 2026-11-30 | Added the CMake build folder `/out/` to the ignore list. | `.gitignore` (original file, two lines added) |
| 2026-11-30 | Removed the include of `streams.h` (DirectShow BaseClasses, not in the Windows SDK) and added local replacements for the two items used from it: a forward declaration of `CFactoryTemplate`, and `FOURCCMap`. | `creavision/videoInput.cpp` |
| 2026-11-30 | Changed `(char**)NULL` to `(void**)NULL` in the camera choice dialog, for the wxWidgets 3.3 API. | `src/viacamcontroller.cpp` |
| 2026-11-30 | Put `case wxLANGUAGE_SPANISH_MODERN` behind a version check, because in wxWidgets 3.3 it has the same value as `wxLANGUAGE_SPANISH`. | `src/wviacam.cpp` |
| 2026-11-30 | Renamed the local `roundf` to `eviacam_roundf`, because the C runtime now defines `roundf`. The behaviour does not change: an exact 0.5 still rounds down. | `wxutil/mousecontrol.cpp` |
| 2026-11-30 | Added instructions for AI assistants and the session log. Added decisions D8 and D9 and the status of step A1. No original file changed. | `CLAUDE.md`, `SESSION_LOG.md` (new), `docs/fork/*` |
| 2026-11-30 | Added a GitHub Actions workflow that builds the Windows x64 program (step A2). Made the plan longer: test methods, steps A1 to A8 and B0 to B9, and open questions. No original file changed. | `.github/workflows/build-windows.yml` (new), `docs/fork/PLAN.md` |
| 2026-11-30 | Added a sentence to the "Click mode" page of the first-run wizard that says how the dwell click works (step A5). The original text does not change, so its translations stay correct. | `src/wwizard.cpp` |
