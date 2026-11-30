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
| 2026-11-30 | A secure update check (step A3, decision D10). The check now asks the GitHub Releases API over HTTPS (`wxWebRequestSync`), reads only the version number, and accepts only digits and dots. It does not download or run anything. "No release yet" is not an error. The old plain-HTTP request to the original author's server is removed. | `src/checkupdates.cpp` |
| 2026-11-30 | The update check is off until the user says yes. The default changes from on to off, and the setting has a new key, `checkUpdatesHttpsAtStartup`, so that an old "yes" for the plain-HTTP check is not used. | `src/viacamcontroller.cpp` |
| 2026-11-30 | The last page of the first-run wizard asks if the program can check for new versions. | `src/wwizard.cpp`, `src/wwizard.h` |
| 2026-11-30 | The "Check for updates" box in the options shows only when the program has the update check. Its value is set only when the box exists. | `src/wconfiguration.cpp` |
| 2026-11-30 | New CMake option `OV_UPDATES_CHECK` (on by default) builds the update check. | `CMakeLists.txt` |
| 2026-11-30 | The link in the update message opens the GitHub releases page of this repository, over HTTPS. | `src/checkupdates_ui.cpp` |
| 2026-11-30 | The links to the original website (About box and donations to the original author) use HTTPS in place of HTTP. They still go to the original author. | `src/website.cpp` |
| 2026-11-30 | Added the Rust workspace for Part B (step B1): three library crates (a One Euro filter with a tremor dead zone; a port of the pointer feel from `pointeraction.cpp` and `mousecontrol.cpp`; a port of the dwell click from `dwellclick.cpp` and `waittime.cpp`), with 77 unit tests, and a CI workflow for them. No original file changed. | `rust/` (new), `.github/workflows/rust.yml` (new) |
| 2026-11-30 | Added the test bench (step B0): a synthetic video maker, a replay tool that runs the original tracker unchanged on a video, a bench script, and a public-domain face image. CMake option `OV_BUILD_TOOLS` (off by default) builds them. No original file changed. | `CMakeLists.txt` (7 lines at the end), `tools/bench/` (new) |
| 2026-11-30 | Added an installer for Windows x64 (step A7): an Inno Setup 7 script, per user by default, with a Start menu entry, an optional desktop icon and an optional start at sign-in. CI installs Inno Setup 7.1.1 after it checks the SHA-256 and the signature, makes the installer, and uploads it. No original file changed. | `installer/openviacam.iss` (new), `.github/workflows/build-windows.yml` |
| 2026-11-30 | The CMake build compiles the 18 translations (`po/*.po`) to `<lang>/LC_MESSAGES/eviacam.mo` next to the program (step A4), with `msgfmt.py` from CPython v3.15.2, copied without change. The build fails if a `.mo` file is missing. No original file changed. | `CMakeLists.txt`, `tools/i18n/` (new) |
| 2026-11-30 | Updated the status of each step in the plan, and added the session log entry for this session. No original file changed. | `docs/fork/PLAN.md`, `SESSION_LOG.md` |
| 2026-11-30 | Added decision D11 (how the software reaches users) and updated the plan for it. No original file changed. | `docs/fork/DECISIONS.md`, `docs/fork/PLAN.md` |
| 2026-11-30 | Fixed the path of the vcpkg binary cache in the Windows CI workflow, so that the cache is saved. No original file changed. | `.github/workflows/build-windows.yml` |
| 2026-11-30 | Fixed the "wrap pointer" overshoot on the left and top sides (plan question Q6). The sign was wrong (`-=` in place of `+=`), so the pointer went too far after it wrapped. Example: pointer at x = 5, move of -10: it now ends at the right edge minus 5, not minus 15. The right and bottom sides do not change. The Rust port has the same fix, and its tests now expect the correct values. | `wxutil/mousecontrol.cpp`, `rust/openviacam-pointer/src/lib.rs` |
| 2026-11-30 | Fixed "wrap pointer" at the corners (plan question Q7). The position was read once only, so when a move crossed two edges, the second warp used the old position of the first axis and undid the first warp. After each warp, the position is now set to the warp point. Example: pointer at (5, 5), move of (-10, -10): it now ends near the bottom-right corner, not at the left edge. The Rust port has the same fix and a new test for the other corner. | `wxutil/mousecontrol.cpp`, `rust/openviacam-pointer/src/lib.rs` |
| 2026-11-30 | The program now sets `dmSize` and clears the rest of `DEVMODE` before it calls `EnumDisplaySettings`. Before, these fields had random values. The system can write extra data into the buffer when `dmDriverExtra` is wrong. | `wxutil/mousecontrol.cpp` |
| 2026-11-30 | Fixed the CPU usage setting "Low". The code stored the "Lowest" period (1500 ms) in place of the "Low" period (800 ms). So "Low" was never kept, and it showed as "Lowest" after a restart. | `src/visionpipeline.cpp` |
| 2026-11-30 | `m_clickMode` has a start value now. `InitDefaults` read it before it had a value. | `src/pointeraction.cpp` |
| 2026-11-30 | The click window controller sets `m_fastMode`, `m_design`, `m_location` and `m_autohide` in the constructor. `InitDefaults` read them before they had a value. | `src/clickwindowcontroller.cpp` |
| 2026-11-30 | A negative gesture action from the settings file is now changed to "disabled". Before, it was used as an index into an empty list, outside its limits. | `src/gestureclick.h` |
| 2026-11-30 | `slog_write` calls `va_end` after `va_start`, as the C standard needs. | `simplelog/simplelog.c` |
| 2026-11-30 | The registry helper for old cameras closes a registry key only when the key was opened. Before, it closed a key handle that had no value if the open failed. | `creavision/crvcamera_cv.cpp` |
| 2026-11-30 | The camera names always end with an end of string. `_snprintf` does not write it when a name is too long for the buffer, so a long camera name could be read past the end. | `creavision/crvcamera_wdm.cpp` |
| 2026-11-30 | The camera list does not write past the end of its array. With more than 20 video devices, the old code wrote outside `deviceNames`. | `creavision/videoInput.cpp` |
| 2026-11-30 | The camera code calls `CoUninitialize` only if its own `CoInitializeEx` worked. wxWidgets starts OLE first, so the call fails, and the extra `CoUninitialize` could stop COM on the main thread. | `creavision/videoInput.cpp` |
| 2026-11-30 | The tracker does not call `cornerSubPix` when the feature area is smaller than 15 x 15 pixels. OpenCV throws an exception there, and the program then ends. A very small tracking area caused this. | `src/visionpipeline.cpp` |
| 2026-11-30 | The CI installer step and the program upload now include the translation folders (`<lang>/LC_MESSAGES/eviacam.mo`). Before, the installer had no translations. | `.github/workflows/build-windows.yml` |
| 2026-11-30 | Made the public pages current and complete. The README shows the real status, CI badges and how to get the test build. A new credits file names the original authors, contributors, sponsors, the fork maintainer and the AI assistants, and lists the third-party software with its licence. The security page shows the current update check. Decisions D12 (the wrap fixes, Q6 and Q7) and D13 (`develop` is the default branch until R1). Facts in the plan that were out of date are correct now. No original file changed. | `.github/README.md`, `.github/SECURITY.md`, `.github/CONTRIBUTING.md`, `docs/fork/CREDITS.md` (new), `docs/fork/DECISIONS.md`, `docs/fork/PLAN.md`, `CLAUDE.md` |
| 2026-11-30 | Added the questions from the code review (Q8 to Q22) to the plan, and the session log entry. No original file changed. | `docs/fork/PLAN.md`, `SESSION_LOG.md` |
| 2026-11-30 | Q8: the last wizard page shows the saved value of "Enable eViacam at startup". Before, the box always showed "off", but the saved setting did not change. | `src/wwizard.cpp` |
| 2026-11-30 | Q9: when the user closes a motion calibration dialog early (Esc or the close box), the calibration ends and the old settings stay. Before, the camera thread could use the dialog after it was destroyed, and the calibration started again. | `src/cmotioncalibration.cpp` |
| 2026-11-30 | Q10: an OpenCV error in the tracker does not end the program now. The error goes to the log, the tracker stops, and a message tells the user to restart the program. Before, the program ended at once with no message. | `src/visionpipeline.cpp`, `src/visionpipeline.h` |
| 2026-11-30 | Q11: the capture loop waits 20 ms when a camera read fails. Before, when the camera was not open, the loop used the old frame again with no pause. | `wxcamwindow/capturethread.cpp` |
| 2026-11-30 | Q12: at exit, the hotkey manager unregisters the hotkeys and removes its handler before it deletes them. Before, a hotkey message in that time called a deleted object. | `src/hotkeymanager.cpp` |
| 2026-11-30 | Q13: the wizard window is destroyed when the wizard ends. Before, each run kept one hidden window until exit. | `src/wwizardmanager.cpp` |
| 2026-11-30 | Q14: the About box shows all lines of `THANKS`. Before, it did not show the last line. | `src/wabout.cpp` |
| 2026-11-30 | Q15: the camera code does not write under `HKEY_LOCAL_MACHINE` now. The function `VfwCamFpsWorkaround` stays, but nothing calls it. | `creavision/crvcamera_cv.cpp` |
| 2026-11-30 | Q16: the camera thread and the face thread use the lock for the first frame and for the face position. Before, some reads and writes had no lock. | `src/visionpipeline.cpp` |
| 2026-11-30 | Q17: a negative `locateFaceTimeout` in the settings file gives the default value (5 seconds). Before, it became a very long wait. | `src/visionpipeline.cpp` |
| 2026-11-30 | Q22: with a dwell time of 0, the progress is 100%. Before, the code divided 0 by 0. The Rust port does the same, with a test. | `wxutil/waittime.cpp`, `rust/openviacam-dwell/src/lib.rs` |
| 2026-11-30 | Q20 (Part B only): the Rust dwell click compares the tolerance with the distance from the place where the countdown started, not with the movement of one frame. A very large movement does not overflow now. New tests. The C++ program does not change. | `rust/openviacam-dwell/src/lib.rs` |
| 2026-11-30 | Decision D14 (the rulings on Q8 to Q22), the plan shows each ruling, and the session log entry. No original file changed. | `docs/fork/DECISIONS.md`, `docs/fork/PLAN.md`, `SESSION_LOG.md` |
| 2026-11-30 | The session log entry shows the state at the close (CI result, branch and worktree removed). No original file changed. | `SESSION_LOG.md` |
