# OpenViacam: plan

First written 2026-11-30, from a survey of the original code at upstream commit
`a4032ed` (eViacam 2.1.4 plus later fixes). Made longer on 2026-11-30, after
step A1. The decisions and their reasons are in `DECISIONS.md`. This file says
what to do, in which order, and how we know that a step is done.

## Purpose

OpenViacam is for people who cannot use a normal mouse. The aim is to preserve
Enable Viacam and to make new software from it, so that a free head mouse stays
available to the people who need it. The audience is small, and that is accepted.

## What the original code is

About 34,000 lines of C++ (C++98 style), with a wxWidgets user interface.

| Area | Files | What it does |
|---|---|---|
| Tracker | `src/visionpipeline.cpp` | Finds the face with a Haar cascade. Then follows corner points in the centre 40% of the face box with Lucas-Kanade optical flow. The pointer velocity is the mean movement of the points. |
| Pointer feel | `src/pointeraction.cpp` | Speed, acceleration, smoothness and "easy stop". |
| Clicks | `src/dwellclick.cpp`, `src/gestureclick.cpp`, `src/clickwindow*.cpp` | Dwell click, gesture click, and the click bar. |
| Mouse output | `wxutil/mousecontrol.cpp` | `SendInput` on Windows, X11 XTest on Linux. |
| Camera input | `creavision/` | DirectShow (the list in `videoInput.cpp`, and OpenCV's DirectShow backend since A6) on Windows, V4L2 on Linux. |
| Build | `CMakeLists.txt` (new), `configure.ac` | CMake and vcpkg on Windows x64 (step A1). Autotools on Linux. |
| Update check | `src/checkupdates*.cpp` | In the original: plain HTTP to `eviacam.crea-si.com` at each start. Replaced by an HTTPS check in step A3. |
| Translations | `po/` | 18 languages. The CMake build compiles them (step A4). |

## Main problems

1. **The tracker drifts.** The face detector is from 2001. After detection, the
   tracker follows texture points with no outlier removal. Motion is relative only.
2. **No Wayland.** On most current Linux desktops the pointer does not move.
3. **The Windows camera layer is old**: wrong camera with more than one webcam, no
   virtual cameras, no 60 fps, freezes.
4. **Plain HTTP update check. No tests.** (Step A3 replaced the check. Step B1
   added tests for the logic that Part B ports.)
5. **New users do not find the click.** In the first test (2026-11-30) the
   maintainer moved the pointer, but did not see how to click.

## How we test

The maintainer does not use a head mouse every day. So we test in four ways, and
each step says which ways it needs.

| Way | Who | What it proves | What it does not prove |
|---|---|---|---|
| **T1. Automatic tests** | CI, at each push | The code builds. Logic (filters, dwell timing, pointer maths) gives the expected numbers. | That a person can use it. |
| **T2. Replay tests** | CI or a local run | The tracker gives the same numbers each time on the same video. Two trackers can be compared with numbers: jitter, drift, lag. | That the videos are like real users. |
| **T3. Smoke test** | The maintainer, with his webcam | The program starts, the pointer moves, a click occurs, the settings save. | That it is good for daily use. |
| **T4. Real users** | Testers who need a head mouse, and their carers or therapists | It is useful. | Nothing more is necessary. |

Rules:

- A step is not done until its "done when" test ran and could have failed.
- The test videos for T2 are of two types. **Synthetic videos**: a still face
  image that moves on a known path, with added tremor and jerks, so that the
  correct answer is known. **Recorded videos**: real head movement from a webcam.
  Videos of real faces are private data. They are never put in the repository
  unless the person in them agrees in writing.
- Synthetic tremor is only a model of involuntary movement. It does not replace T4.
- Each release says which tests it passed.
- The T3 checklist for R1 is in `TEST-T3.md`.

## Part A: preserve the original (C++)

Part A changes as little as possible. Each change goes into `CHANGES.md`.

| Step | Work | Done when | Test | Status |
|---|---|---|---|---|
| A1 | CMake + vcpkg build on Windows x64, with current OpenCV and wxWidgets. | It builds, and it moves the pointer with a real webcam. | T3 | **Done** 2026-11-30 |
| A2 | CI on GitHub Actions for the Windows build, with a vcpkg binary cache. The program is a download on each run. | The workflow is green on `develop`, and the download starts on a clean PC. | T1, T3 | CI green on `develop` (2026-11-30). T3 on 2026-12-01: the CI installer downloads, installs and runs on the maintainer's PC. Not yet: a PC with no build tools (T3 test 1.4). |
| A3 | A secure update check (D10). The old plain-HTTP check is already off: only Autotools can turn it on, and its default is "off". Replace it with a check over HTTPS against GitHub Releases, which only shows a message. Off until the user says yes. Hide the settings box when the check is not in the build. | No plain-HTTP request in any build. With the check on, a newer test release shows the message; with a bad certificate, the check fails safely. | T1, T3 | **Tested 2026-12-01 (T3 section 8):** off by default; "No updates available" from the menu, after the fix Q31. Not tested: a newer test release, and a bad certificate. |
| A4 | Compile the translations (`po/*.po` to `.mo`) in the CMake build and put them next to the program. | The program shows its menus in Spanish and in Italian when the system language is Spanish or Italian. | T3 | Built (2026-11-30): 18 catalogs, with CPython's `msgfmt.py`. Not tested: the program in another language (T3). Standard buttons: the wxWidgets catalogs of 15 languages are in the build since 2026-12-01 (Q57). The nine texts that OpenViacam added are in the `.po` files as drafts (Q58). Not tested yet: T3 section 7. |
| A5 | First run: explain the click. Change the text of the first-run wizard so that it says how the dwell click works (keep the pointer still), and where the click bar is. Text only. | A person who never used the program clicks a button in the first minute, with no help. | T3, then T4 | **Tested 2026-12-01 (T3 section 2):** the text shows, and the maintainer clicked the test button with the head mouse. T4 (a new user) is still to do. |
| A6 | Camera list: stable device IDs, and virtual cameras (for example OBS). | Two cameras are listed and opened correctly. The choice is the same after a restart. | T3 (the OBS virtual camera can be the second camera) | Built (2026-11-30). A test program with the camera library listed two cameras on the maintainer's PC, a webcam and the OBS virtual camera, each with a stable ID, and read a frame from each. Not tested in the program (T3): select the second camera, restart, and check that it is the same camera. |
| A7 | Installer for Windows x64 (Inno Setup, see Q3), made by CI. Start menu entry, uninstall, optional start with Windows. | A person who does not build software installs it, uses it and removes it. | T3, then T4 | Built in CI (2026-11-30): a 10.8 MB setup file, not signed yet. **T3 on 2026-12-01:** install, Start menu entry, start at sign-in (the setting) and the program pass (sections 1 to 3). **2026-12-02:** uninstall (section 9) passes. The sign-in step 9.3 was replaced by a check of all sign-in start places (see `TEST-T3.md`). T3 is done for R1 (sections 1, 2, 3, 8 and 9 pass). |
| A8 | Linux: the original Autotools build in CI on the current Ubuntu. Fix only what stops the build. | CI is green for Linux. | T1 | Built (2026-11-30): the full build passes in an Ubuntu 26.10 container on the maintainer's PC (the program and 18 translation files; no tracked file changes). CI on GitHub green on `develop` (2026-11-30). |

### Gate P: going public

Before the repository becomes public (D5):

1. A check of all tracked files and of the full history for private content
   (names, private paths, secrets).
2. The maintainer's word.

**Passed 2026-11-30.** The check found no private content (three small notes,
none to fix), and the maintainer said yes. The repository is public.

Going public also makes GitHub Actions free for this repository. A private
repository pays for Windows minutes. This is a reason to go public before CI
runs often (see Q2).

### Release R1: the first public preview

After A2, A3, A5 and A7, and Gate P:

The steps and the text of the release page are in [RELEASE-R1.md](RELEASE-R1.md).

**Done 2026-12-02: release 2.2.0** (tag `v2.2.0` on `d220268`, the commit that CI
built). The attestation check with `--source-ref refs/heads/main` accepts the
installer and `eviacam.exe`, and the SHA-256 values on GitHub are the same as on
the release page. In the installed program, **Check for updates** says "No
updates available" (step 9). GitHub Pages is live. The default branch is `main`
again (D13 ended). Next: item 2 below (SignPath).

1. A preview release on GitHub Releases: the installer and a zip file. The page
   says that it is a preview, which tests it passed, and that it is not signed yet.
   The page also gives the SHA-256 of each file, says that GitHub is the only
   download place, and tells how to check the build attestation (Q56).
   It is a normal release (not marked "pre-release"), with a tag of digits and
   dots only, so that the update check can find it (D16). The version of the
   program must go up to the version of the tag first; if not, the update check
   of R1 shows R1 itself as a newer version. The version is 2.2.0 (D19).
2. Apply to SignPath Foundation for free code signing. Their conditions include
   a public repository, an open-source licence, an automatic build, and an earlier
   release. R1 gives the earlier release.
3. Then a signed release R2, and a `winget` package.
4. Find testers (T4). For example: associations for people with cerebral palsy or
   motor neurone disease, assistive technology services, and the users who open
   issues on the original project. Only with the maintainer's word, and he
   chooses who to ask.
5. A short note to the original author that the fork exists. Only with the
   maintainer's word.

### Open issues of the original project (triage of 2026-12-02)

On 2026-12-02, 26 issues were open on `cmauri/eviacam`. Each one was compared
with the code of OpenViacam on that day. Version 2.2.2 holds the fixes for #10,
#16 and #50, and the program name in the titles (Q32).

| Issue | Problem | Status in OpenViacam | Next |
|---|---|---|---|
| #4 | Start with Windows does not work on Windows 10 64-bit | **Fixed** in 2.2.0 (A7). Tested by the maintainer (T3). | - |
| #30 | The code does not build on Windows | **Fixed** (A1, A2): CMake build, and CI builds each commit. | - |
| #45 | A user asks for a ready Windows build of the latest version, for a 1080p 60 fps camera | **Partly:** 2.2.x is that build. 1080p and 60 fps are not supported (see #18). | B3 |
| #44 | The camera freezes, and the user must restart the program | **Fixed for 2.2.1** (F1, Q61). Built, not tested. | Test of 2.2.1 |
| #48 | Virtual cameras (OBS) are not in the list | **Fixed on Windows** (A6). Not tested in the program. Linux not checked. | Linux test |
| #42 | The wrong camera opens when there are several cameras | **Fixed on Windows** (A6, stable IDs). The report is from Linux, which A6 does not change. | Linux test |
| #12 | "Camera not detected" on a tablet | **Partly:** since 2.2.1, a camera that does not open is tried again. Tablet cameras are not tested. | - |
| #31 | Move the click bar | **Linux: already possible:** Options > Profile options > Click > Location (floating, or docked at the top, bottom, left or right). **Windows: not in the options window.** The choices "Location" and "Auto-hide" are only in the Linux build (`#if defined(__WXGTK__)`, `src/wconfiguration.cpp`). The Windows program reads a saved location and applies it, but no person can choose it, and it is not tested on Windows (Q66). (Corrected on 2026-12-02: the first triage said "already possible" for all systems.) | Q66, then answer on the issue |
| #43 | Hold a mouse button while the pointer moves | **Already possible:** the drag action of the click bar. | Answer on the issue |
| #10 | The camera settings do not open | **Fixed in 2.2.2 on Windows:** the camera driver's own settings window. It also failed on Windows before (the OpenCV camera had no settings). Built, not tested. | Test of 2.2.2 |
| #16 | The picture is flipped two times with a camera that mirrors by itself, so the pointer moves the wrong way | **Fixed in 2.2.2:** the option "Mirror the camera image" (default on). Built, not tested. | Test of 2.2.2 |
| #50 | Hide the green dots and the blue frame | **Fixed in 2.2.2:** the option "Show the tracking marks" (default on). Built, not tested. | Test of 2.2.2 |
| #14, #29 | GTK 3, and a crash from a mix of GTK 2 and GTK 3 | **Fixed (A8):** pure GTK 3. On 2026-12-02 the program started in WSL on Ubuntu 26.04 with no GTK error. | - |
| #22, #33 | "cvCreateCameraCapture doesn't support legacy API", and the program stops | **Fixed (A8):** the current OpenCV interface. On 2026-12-02 the program started in WSL and showed its window. | - |
| #27 | A crash in GStreamer at start | **Not seen** on 2026-12-02 in WSL: GStreamer gave a warning only. | Linux test |
| #35, #46 | Many `[libwebcam]` errors, and no window | **Not known.** The compile error of #35 is fixed (A8). On Linux the program still makes the camera list with libwebcam (driver 0, `src/viacamcontroller.cpp`), so the messages can still show with a camera. The WSL test of 2026-12-02 had no camera, so it shows nothing about this. (Corrected on 2026-12-02: the first triage said "libwebcam is not used", which was wrong.) | Linux test |
| #5, #19, #26 | An assert or a crash after the camera opens | **Not known:** the WSL test had no camera. | Linux test |
| #6 | Linux: "Start at user logon" gives "No such file or directory" | **Not checked.** | Linux test |
| #18 | 60 fps cameras | **Open.** | B3 (Media Foundation) |
| #32 | Two screens | **Open.** | F7, B3 |
| #47 | Dark mode | **Open.** The F list calls it appearance only, but for a user who is sensitive to light it is access. `egui` gives it with little work. | B3 |
| #21 | macOS | **Open.** Not in the plan. | - |

On 2026-12-02 the Linux build of 2.2.1 was installed in WSL (Ubuntu 26.04 LTS).
With no camera, the program showed its message "Not detected any camera" and
stopped (Q62 limit 1). The webcam of the maintainer did not work through
`usbipd` in WSL (a USB 3 timeout), so a Linux test with a camera needs a real
Linux PC.

Later, and only with the maintainer's word: a short comment on the issues that
OpenViacam fixes (#4, #30, #44, #45, #48), after the note to the original author
(item 5 above).

### Linux path (decided 2026-12-02)

The Linux program moves the pointer, clicks and sends keys only with XTest, a
part of X11 (`wxutil/mousecontrol.cpp`, `src/keyboardcode.cpp`). Most Linux
desktops now use Wayland. On Wayland, a normal program cannot move the pointer
of the desktop, and on many current desktops (for example GNOME) there is no
X11 session. Thus the Linux program probably cannot move the pointer on most
current desktops. X11 also has no isolation between programs (each program can
read the keys and the screen of all other programs), and the maintainer wants
Wayland as the target. systemd is not a factor: the program does not use it,
and start at sign-in uses an XDG autostart file.

The steps, in this order:

1. **Test on a real Linux PC** (for example from a live USB stick) with a
   webcam, in an X11 session (for example Xfce) and in a Wayland session (GNOME
   or KDE). This shows if the camera and the tracker work on Linux, and which
   old issues stay open.
2. **Version 2.3.0: three input backends,** chosen at start. This is an
   exception to rule 3 (new features go to Part B), by the maintainer's word on
   2026-12-02, because Linux users need a program that works before Part B is
   ready.

   | Desktop | Backend |
   |---|---|
   | X11 (Xfce, LXDE, Openbox, i3, Cinnamon, MATE, LXQt on X11) | XTest, as now |
   | GNOME and KDE Plasma on Wayland | The RemoteDesktop portal with libei. The desktop asks the user one time for permission, and a restore token keeps the permission. |
   | Other Wayland compositors (sway, Hyprland, niri, labwc, LXQt on Wayland) | `uinput` (a virtual input device of the kernel). Only if the user sets it up with a udev rule, because it lets the program send input without the desktop's permission. Off by default, with clear instructions. |

   On Wayland, a program cannot draw over other windows and cannot dock a bar
   on GNOME. Thus on Wayland the click bar is "Floating", and the dwell
   countdown shows in the click window, not at the pointer.

   Accessibility risk: the first permission dialog of the portal comes before
   the head mouse works. The user needs the keyboard, a helper or a voice tool
   for this one step. The guide must say this.

   Before the work starts, check from their sources: which versions of GNOME,
   KDE and the portal support libei, and what each small compositor supports.
   **Done 2026-12-02:** see "Check of the sources" below. It proposes changes
   to this table (Q63 to Q65).
3. **Packages, after step 2:** the source tarball on the release page, and an
   AUR PKGBUILD for Arch. For Debian and Ubuntu, contact the Debian maintainer
   of the `eviacam` package (issue #33 shows `2.1.4-2` from the Ubuntu archive),
   and do not host our own repository. Flatpak (Flathub) after the portal
   backend, because the Flatpak sandbox can use the portal. Snap last, because
   it blocks input to the desktop without special permission from Canonical.

#### Check of the sources (2026-12-02)

Each fact below comes from the source code, the release tags or the release
notes of the project, read on 2026-12-02. No fact is tested on a Linux PC yet.
Current stable versions on that day: Mutter 51.2, KWin and the KDE portal
6.8.4, libei 1.6.0, xdg-desktop-portal 1.22.1, libportal 0.11.0, sway 1.12,
labwc 0.20.3, Hyprland 0.57.2, niri 26.04, COSMIC portal `epoch-1.12.0`.

The portal: `ConnectToEIS` (libei) and the session persistence
(`persist_mode`, `restore_token`) are both in version 2 of the RemoteDesktop
interface (`data/org.freedesktop.portal.RemoteDesktop.xml` in
xdg-desktop-portal).

| Desktop | How a program sends input | First version | Permission kept after a restart | Source |
|---|---|---|---|---|
| GNOME | Portal, `ConnectToEIS` (libei) | GNOME 45: the EIS client of Mutter and the EIS socket of the GNOME portal are both first in 45 | Yes, since GNOME 45 | Mutter `src/backends/meta-eis-client.c` (commit `a20aa28a`); GNOME portal commits `47cad43c` and `01113c69` |
| KDE Plasma | Portal, `ConnectToEIS` (libei) | Plasma 6.1: the libeis plugin of KWin and `ConnectToEIS` of the KDE portal are both first in 6.1 | **Only since Plasma 6.8.0.** Two fixes ("Fix not persisting sessions", and a fix of the restore) are first in 6.8.0. On 6.1 to 6.7, the user probably must give the permission again after each restart (not tested). | KWin commit `499d006e`; KDE portal commits `6db5e848`, `cdb8e76a`, `9025472b` |
| COSMIC | Portal, `ConnectToEIS` (libei) | `epoch-1.7.0` | The portal has the persist modes (not tested) | COSMIC portal `src/remote_desktop.rs` (commit `e22d877`) |
| sway, labwc | Wayland protocols `wlr-virtual-pointer-unstable-v1` and `virtual-keyboard-unstable-v1`. No portal and no permission dialog. | In the current source (first version not checked) | No dialog | sway `sway/input/input-manager.c`; labwc `src/seat.c` |
| Hyprland | The same two protocols | In the current source (first version not checked) | No dialog | Hyprland `src/protocols/VirtualPointer.cpp`, `VirtualKeyboard.cpp` |
| niri | The same two protocols. The virtual pointer is first in v25.02. Limit: the compositor's own key binds do not work through the virtual keyboard. | v25.02 | No dialog | niri v25.02 release notes; `src/niri.rs` |

The portals of the small compositors have no RemoteDesktop: `wlr.portal`
(xdg-desktop-portal-wlr, used by sway, Wayfire, river and others) and
`hyprland.portal` list only screenshots, screen cast and other interfaces.
Thus the portal backend cannot work there.

What this changes:

1. **The absolute position works on all paths.** Mutter gives an absolute
   pointer device with one region for each monitor when the session has no
   screen cast (`meta-remote-desktop-session.c`, `initialize_viewports`). Thus
   on GNOME the user gives only the remote-control permission, not screen
   sharing. KWin and COSMIC also give an absolute device. The wlr protocol has
   `motion_absolute`.
2. **On Wayland, the program cannot read the position of the pointer.** The
   program reads the real position at each frame (`GetPointerLocation` in
   `wxutil/mousecontrol.cpp`, called from `src/pointeraction.cpp` and
   `wxutil/wxappbar.cpp`). It uses it for the working area, "wrap pointer",
   absolute mode and the click bar. `XQueryPointer` gives a correct value only
   when the pointer is over an X window. Thus each Wayland backend must keep
   its own copy of the position and send only absolute moves (Q64).
3. **The small compositors do not need `uinput`.** sway, labwc, Hyprland and
   niri accept the wlr virtual pointer from a normal program, with no root, no
   udev rule and no dialog (Q63).
4. **COSMIC is a fourth desktop for the portal backend** (Q65).
5. **KDE before 6.8 asks again after a restart.** The guide must say this,
   because each dialog comes before the head mouse works.

Still to check in step 1 (the real Linux test): the text of the dialog on
each desktop, and if a person can answer it with the keyboard only.

## Part B: new software (Rust)

Part B is a new program. It takes the logic of the original (pointer feel, clicks,
click bar), and it has a new tracker. It replaces Part A only when it is better
on the T2 numbers and real users (T4) agree.

### Technology choices (versions looked up 2026-11-30)

| Area | Choice | Why |
|---|---|---|
| Language | Rust, latest stable (1.100.1) | D3. |
| Inference | `tract` 0.23.11 | Pure Rust, stable, no large DLL. (`ort` 2.0 is a release candidate only, so it is not "latest stable".) |
| Face detection | YuNet (OpenCV model zoo) | Small and fast. Licence to check in B2. |
| Face landmarks | MediaPipe face landmark model (Apache-2.0), as ONNX | 478 points, head pose. Licence and conversion to check in B2. |
| User interface | `egui` 0.37 with AccessKit | AccessKit makes the interface readable by screen readers and other assistive tools. |
| Windows camera | Media Foundation through `windows` (windows-rs) | Direct access, 60 fps, virtual cameras. |
| Linux camera and pointer | V4L2. Pointer: XTest on X11, the portal with libei on GNOME and KDE, `uinput` as an opt-in for other compositors (Linux path, 2026-12-02) | The portal asks the user for permission. `uinput` works everywhere, but it needs a udev rule and skips the desktop's permission, so it is not the default. |
| Settings | TOML files | Easy to read and to copy between computers. |
| Install and update | Velopack 1.2.161 (D11) | One-click install, background updates with a signature check (D10 stage 2). Official Rust crate. |

### Steps

| Step | Work | Done when | Test |
|---|---|---|---|
| B0 | **Test bench.** (a) A synthetic video maker: a still face image, a known path, added tremor and jerks. (b) A replay tool for the Part A tracker: it reads a video and writes the pointer movement to a CSV file. (c) Reference numbers for Part A: jitter, drift, lag. | A video set and reference numbers exist, and the same video gives the same numbers twice. | T1, T2 |
| B1 | **Logic first, with no camera.** Rust workspace. Crates for: the One Euro filter and a tremor dead zone; the pointer feel (port of `pointeraction.cpp`); the dwell click state machine (port of `dwellclick.cpp`); the gesture click (port of `gestureclick.cpp`). Unit tests for each. | All unit tests pass in CI. Port tests show the same output as the C++ code on the same input. | T1 |
| B2 | **Tracker.** Face detection, landmarks, head pose, in a library crate. Check the licence of each model. | On the T2 videos: less jitter and no drift, against the Part A reference. | T2 |
| B3 | **Program skeleton.** Camera input (Media Foundation), pointer output (`SendInput`), settings, a tray icon, a window with the camera image. | The pointer moves with the webcam. | T3 |
| B4 | **Clicks.** Dwell click, the click bar (left, right, double, drag), gesture click. | Same behaviour as Part A on the T2 videos. A person can click every button of a test window. | T2, T3 |
| B5 | **New features.** Absolute mode (a neutral head is the screen centre), re-centre, new click methods from landmarks (long blink, mouth open, eyebrow raise). | A user can click without dwell. | T2, T3, T4 |
| B6 | **First-run wizard for a carer or a therapist.** Camera position check, one test for each click method, a speed test, and profiles. | A carer who never saw the program sets it up for a user in ten minutes. | T4 |
| B7 | **Linux.** V4L2. Pointer: the three backends of the Linux path (Part A, 2.3.0): XTest on X11, the portal with libei on GNOME and KDE, `uinput` only when the user sets it up. | The pointer moves on GNOME on Wayland and on KDE Plasma. | T3 on a Linux PC or a virtual machine with a webcam |
| B8 | **Packaging (D11).** Velopack installer and signed updates; `winget`; a Microsoft Store test (can the packaged program use the pointer at a UAC prompt?); Linux packages (the order of the Linux path: tarball and AUR, Debian through its maintainer, Flatpak with the portal, Snap last). | A person installs it with no help, and an update arrives and installs with no action from the user. | T3, T4 |
| B9 | **Release 1.0 of Part B.** Only when T2 numbers are better than Part A and testers agree. Part A then gets fixes only. | Testers say that they prefer it. | T4 |

### Status of Part B

- **B0, done for (a) and (b)** (2026-11-30): six synthetic scenarios, a replay
  of the original tracker, and the same numbers on each run. Reference numbers
  for Part A (`tools/bench/run-bench.ps1`; synthetic video of one still face
  image, so the numbers are easy ones):

  | Scenario | Jitter (px) | Residual (px) | Drift (px) | Correlation | Gain |
  |---|---|---|---|---|---|
  | still | 0.0061 | 0.0061 | 0.03 | - | - |
  | slow-pan | - | 0.022 | 0.16 | 0.9998 | 1.0002 |
  | circle | - | 0.028 | 0.86 | 0.9999 | 0.9994 |
  | tremor | - | 0.272 | 0.27 | 0.971 | 1.0006 |
  | jerks | 0.007 | 1.63 | 63.6 | 0.691 | 0.544 |
  | pan-tremor | - | 0.276 | 1.24 | 0.986 | 0.998 |

  The original tracker follows smooth movement well, but it loses its points
  after sudden jerks and drifts by about 64 px. Still to do: more face images,
  and recorded videos of real movement.
- **B1, done** (2026-11-30): three crates (filter, pointer feel, dwell click),
  77 unit tests. CI is green on Windows and Linux.

### Feature list for Part B (2026-12-01)

At the maintainer's word, one AI agent (Claude Fable 5.2) read the code and
made a list of features that remove a barrier for a user. It changed no file.
The list was recorded here on 2026-12-02, and each item was checked against the
code of that day. The order is the agent's rank: item 1 is first, because each
other feature is of no use when the pointer stops and the user cannot start it
again alone. F1 is fixed in Part A for 2.2.1 (Q61, built, not tested by a person); the other items are not built yet.

| No. | Feature | Problem for the user | Found in the code | Step |
|---|---|---|---|---|
| F1 | **Automatic recovery** when the camera or the tracker fails | A user who is alone has no other input. After a tracker error, the message says "Restart eViacam", but the pointer does not move, so the user cannot do it. | The tracker stays stopped after an error (`src/visionpipeline.cpp`, Q10). A failed camera read waits and never opens the camera again (`wxcamwindow/capturethread.cpp`). With no camera at start, the program ends. | B3 (a rule for the skeleton). Part A: fixed for 2.2.1 (Q61). |
| F2 | **Clicks in administrator windows** and in the Windows on-screen keyboard (`uiAccess`) | Windows blocks input from a normal program into windows of a higher level. The user cannot click there. | No manifest with `uiAccess` (Q55). It needs a signed program in a protected folder. | Part A at R2, then B8 |
| F3 | **Scroll action** in the click bar | The user must drag a thin scroll bar with two exact dwells. Many programs hide the scroll bar. | No wheel output in `src`, `wxutil` or `rust`. | B4 |
| F4 | **"Keep these settings?"** with automatic undo, as Windows does for the screen resolution | A user changes the speed, the dwell or the working area, the pointer becomes unusable, and the user cannot change it back. | Only the working area has a warning (`src/wconfiguration.cpp`). | B3 (settings) |
| F5 | **A dwell area that fits the screen and the user's movement** | A user with tremor or athetoid movement cannot keep the pointer in a few pixels, so no click occurs. Q20 makes the rule stricter. | The limit is 0 to 5 px (`src/wconfiguration.cpp`), 8 px in Rust (`rust/openviacam-dwell`), with no display scale. | B1, with the range from T4 (B6) |
| F6 | **Keep the user's face** when a second person is in the picture | A carer leans in, and the pointer follows the carer. | The detector takes the biggest face (`src/visionpipeline.cpp`). | B2, with a T2 video of two faces |
| F7 | **More than one monitor** | The pointer probably cannot go to a second screen (not tested). | Only the primary screen is used, with a TODO (`wxutil/mousecontrol.cpp`). | B3 |

Rejected by the agent as appearance only, with no barrier removed: a dark mode,
usage statistics, themes for the pointer and the click bar, and cloud sync of
profiles (a TOML file copy does the work).

## Decisions that wait for the maintainer

| No. | Question | Recommendation |
|---|---|---|
| Q1 | A3: remove the update check, or make it secure? | **Decided 2026-11-30: a secure update method (D10).** |
| Q2 | When does the repository go public? | **Decided 2026-11-30: public now** (Gate P passed). |
| Q3 | A7: which installer? | **Done 2026-11-30: Inno Setup 7.1.1**, made by CI (A7). |
| Q4 | Find testers, and whom to ask. | The maintainer chooses. |
| Q5 | The note to the original author. | Send it at R1, so that there is something to show. |
| Q6 | The original program has a bug: when "wrap pointer" is on, a move past the left or top edge goes too far, by two times the distance from the pointer to the edge (`wxutil/mousecontrol.cpp`, the sign of the overshoot). Fix it in Part A? | **Decided 2026-11-30: fixed**, as a small separate change, in the C++ program and in the Rust port. Built, not tested by a person. |
| Q7 | A second wrap bug in the original program: at a corner, a move crosses two edges, and the second warp uses the old position of the first axis, so it undoes the first warp (`wxutil/mousecontrol.cpp`). Fix it in Part A? | **Decided 2026-11-30: fixed**, in the C++ program and in the Rust port. After each warp, the position is set to the warp point. Built, not tested by a person. |

### Questions from the code review of 2026-11-30

Two review agents read the C++ program, the camera code, the Rust crates and the
build. They fixed 11 clear defects in the code and one in CI (see `CHANGES.md`).
The items below change behaviour, or are not certain, so the maintainer decides.
He accepted the recommendations on 2026-11-30 (D14).
Each item is a finding of a review. Check it again before a fix.

| No. | Question | Recommendation |
|---|---|---|
| Q8 | Last page of the first-run wizard: the box "start with Windows" always shows "off", but the saved setting can stay "on" (`src/wwizard.cpp`, `OnWizardpageFinalPageChanged`). Fix it? | **Decided 2026-11-30: fixed** (D14). The box is "Enable eViacam at startup" (Windows has no "start with Windows" box on this page). It now shows the saved value. Built, not tested by a person. |
| Q9 | Motion calibration: if the user closes a calibration dialog early (Esc), the program can use a NULL dialog pointer (`src/cmotioncalibration.cpp`, `InitMotionCalibration`). Fix it? | **Decided 2026-11-30: fixed** (D14). Esc or the close box now ends the calibration, and the old settings stay. Before, the calibration also started again. Built, not tested by a person. |
| Q10 | Any OpenCV error during tracking ends the program at once, with no message (`src/visionpipeline.cpp`, `ProcessImage`, `exit(1)`). The user loses the pointer with no warning. Fix it? | **Decided 2026-11-30: fixed** (D14). The error goes to the log, the tracker stops, and a message tells the user to restart the program. Built, not tested by a person. |
| Q11 | After a failed camera read, the capture thread uses the old frame again in a loop with no pause (`wxcamwindow/capturethread.cpp`, about line 80). Fix it? | **Decided 2026-11-30: fixed** (D14). The check found that a failed read empties the frame, so the loop waits. The busy loop happened only when the camera was not open. The loop now also waits when the read fails. Built, not tested by a person. |
| Q12 | At exit, a hotkey message can call a deleted object (`src/hotkeymanager.cpp`; the code has a TODO). The time window is very small. Fix it? | **Decided 2026-11-30: fixed** (D14). At exit, the program unregisters the hotkeys and removes the handler before it deletes them. Built, not tested by a person: test the hotkeys. |
| Q13 | The wizard window is hidden at the end, never destroyed. Each wizard run keeps one hidden window until exit (`src/wwizardmanager.cpp`). Fix it? | **Decided 2026-11-30: fixed** (D14). The wizard window is destroyed when it closes. Built, not tested by a person: open the wizard two times, end it once with "Finish" and once with "Cancel". |
| Q14 | The About box does not show the last line of `THANKS` (`src/wabout.cpp`). Fix it? | **Decided 2026-11-30: fixed** (D14). Built, not tested by a person. |
| Q15 | The camera code writes a value under `HKEY_LOCAL_MACHINE` at each start (`creavision/crvcamera_cv.cpp`, `VfwCamFpsWorkaround`). It has no effect without administrator rights. Remove it? | **Decided 2026-11-30: fixed** (D14). The program does not call this function now. Built, not tested by a person. |
| Q16 | Two small thread races in the tracker: the first frame is copied before the lock (`src/visionpipeline.cpp`, about line 335), and the face position has no lock. Fix them? | **Decided 2026-11-30: fixed** (D14). Both threads now use the lock for the first frame and the face position. Built, not tested by a person. |
| Q17 | A negative `locateFaceTimeout` in the settings file becomes a very long wait (`src/visionpipeline.cpp`, about line 496). Fix it? | **Decided 2026-11-30: fixed** (D14). A negative value now gives the default (5 seconds). Built, not tested by a person. |
| Q18 | The camera list leaks a little memory once at each start (`creavision/videoInput.cpp`, `listDevices`). Fix it? | **Decided 2026-11-30: no change** (D14). |
| Q19 | Code that the Windows program never runs has defects: the DirectShow capture path (`CCameraWDM::DoQueryFrame`, `videoInput` capture). The program uses the OpenCV camera path. Fix it? | **Decided 2026-11-30: no change** (D14). Fix it only if a step starts to use that code (for example A6). |
| Q20 | The dwell click compares the movement of one frame with the tolerance, not the distance from the place where the countdown started (`src/dwellclick.cpp`, with a TODO; Rust `ODD:`). A slow drift of 2 pixels each frame clicks where the pointer ends. Change it? | **Decided 2026-11-30: changed in Part B only** (D14). The Rust dwell click uses the distance from the start place, with tests. Part A keeps the old rule. |
| Q21 | "Easy stop" works on each axis alone, not on the length of the movement (`wxutil/mousecontrol.cpp`; Rust `ODD:`). A diagonal movement with one small axis moves on the other axis only. Change it? | **Decided 2026-12-01: no change until a user of a head mouse is asked** (D17). It changes the feel, and it can be intended. Ask during T4. |
| Q22 | A dwell time of 0 (only from a settings file edited by hand) divides 0 by 0 (`wxutil/waittime.cpp`; Rust `ODD:`). The result is not defined in C++. Fix it? | **Decided 2026-11-30: fixed as review A said** (D14). With a wait time of 0, the progress is 100%, in the C++ code and in the Rust port (with a test). |

Reviewed with no change: the wrap limit is one pixel past the screen (Windows
limits the movement); five special keys use a different conversion path (the
default hotkeys are not affected); and the other `ODD:` places in the Rust port
are harmless quirks (rounding, strict comparisons, the speed limit, the
acceleration ramp, the 49.7-day timer wrap).

### Questions from the review before R1 (2026-11-30)

Two review agents read the release path (CI, installer, update check, Linux
build) and the C++ changes of A6 and D14. The clear defects are fixed (see
`CHANGES.md`). The items below change how R1 is published, or are small defects
of the original program, so the maintainer decides.

| No. | Question | Recommendation |
|---|---|---|
| Q23 | The update check asks GitHub for the latest release (`/releases/latest`). GitHub never gives a release that is marked "pre-release" there, and the check reads only a tag of digits and dots (`v2.2.0`). If R1 is a pre-release, or has a tag such as `v2.2.0-preview.1`, no program ever sees it as an update. How do we publish R1? | **Decided 2026-12-01: a normal release with a numeric tag** (D16), for example `v2.2.0`. Its title and notes say "preview". |
| Q24 | A GitHub rate limit (status 403) or another status gives the general message "Something bad happened" (`src/checkupdates.cpp`). | **Decided 2026-12-01: no change** (D18). The check runs only at the start of the program (when the user turned it on) and from the menu, so a rate limit is unlikely. Part A changes as little as possible. |
| Q25 | A per-user install and an install for all users can be on one PC at the same time, each with its own uninstall entry (Inno Setup behaviour). | **Decided 2026-12-01: no change** (D18). Note it in the release notes if a tester meets it. |
| Q26 | Original program: when the update check ends before its thread, it waits for the thread (`wxThread::This()->Sleep(1)` in a loop; `This()` is NULL on the main thread, but `Sleep` is static, so in practice this works). This occurs when the user closes the dialog of a check from the menu before the answer comes: then the window does not respond until the check ends, up to 20 seconds (two network timeouts of 10 seconds; `src/checkupdates.cpp`, `src/wviacam.cpp`). | **Decided 2026-12-01: no change** (D18). It occurs only with a slow network, and only after the user starts a check and closes it at once. |
| Q27 | Original program: the dialog of a check from the menu is never deleted (`LaunchForeground` in `src/checkupdates_manager.cpp`). Each check from the menu keeps one closed dialog in memory until exit. | **Decided 2026-12-01: no change** (D18). The leak is small. |
| Q28 | Original program: `CAutostart::IsEnabled` has `assert(false)` on Windows (`src/cautostart.cpp`). Nothing on Windows calls it. | **Decided 2026-12-01: no change** (D17). |
| Q29 | Found in T3 (test 8.3): the About box shows the error "can't open file ...\THANKS", and no thanks. The program reads `THANKS` next to `eviacam.exe` (`src/wabout.cpp`). The CMake build did not copy it there, and the CI installer step copies only named files and files with an extension. The Linux build installs it (`Makefile.am`). | **Decided 2026-12-01: fixed.** CMake copies `THANKS`, and the CI installer step and the program upload include it. Built, not tested by a person: do test 8.3 again with the new installer. |
| Q30 | Found in T3: while a dialog is open (for example a message box), the camera picture in the main window updates very slowly. The status bar still shows the full frame rate. The capture thread tracks the face and moves the pointer; it only asks the main window to redraw (`wxcamwindow/camwindow.cpp`, `DrawCam`), and the main window does these requests late while a dialog is open. This is the original code. Not yet checked by a person: does the pointer still move smoothly while a dialog is open? | Not for R1. Check the pointer in T3; if it moves smoothly, only the picture is slow. |
| Q31 | Found in T3 (test 8.2): **Help > Check for updates** shows "Conection failed: api.github.com", but GitHub answers (status 404: no release yet). wxWidgets 3.3 sets the state "failed" also for an HTTP status of 400 or more (`GetResultFromHTTPStatus` in its `webrequest.cpp`), so the code stopped before its own 404 test (`src/checkupdates.cpp`). | **Decided 2026-12-01: fixed.** The code reads the answer first: 404 means "no release yet", another status gives the general message (as Q24 expected), and only no answer at all is a connection failure. Built, not tested by a person: do test 8.2 again with the new installer. |
| Q32 | Found in T3: the About box and the help describe only the original Enable Viacam. A user cannot see that this is OpenViacam, or where to report a problem. | **Decided 2026-12-01: the About box shows OpenViacam first, for R1.** The maintainer chose the layout of VeraCrypt (based on TrueCrypt): the name OpenViacam and its version at the top, who releases it, a link to the repository on GitHub, and a copyright line for the OpenViacam contributors. Below, a section "Based on Enable Viacam" has the original logo, copyright line, donation and website links; the thanks and the licence follow, all unchanged. The window title is "About OpenViacam". The new texts are in English only until translators add them. The rest of the program (main window, wizard) and the help still say Enable Viacam or eViacam: a decision for after R1. Built, not tested by a person. **2026-12-02, for 2.2.2:** at the maintainer's word, the title of the main window, the text of the tray icon and the titles of the message boxes say OpenViacam (18 places). The translated texts that say eViacam or Enable Viacam (the wizard, some messages, the help) do not change yet, because each change needs new translations. Built, not tested. **2026-12-02, for 2.2.3:** the maintainer's test of 2.2.2 found a message box with the title "eViacam warning". At his word, all the texts of the program that named eViacam or Enable Viacam now say OpenViacam: six more titles (the fixed name, as in 2.2.2) and 14 texts. In each of the 18 languages, only the name changed in the translation, so no translation was lost. Where an old translation read "Enable" as a verb (the title of the wizard, the link to the website), the translation was written again with its own words (ar, el, fr, he, it, lt, pt_BR, ru). "Based on Enable Viacam" in the About box stays. The help pages do not change. Built, not tested. |
| Q33 | Found in T3: with "Enable eViacam at startup" on, pointer control is on from the first second. If the head is still while the pointer is on a button (for example Options in the toolbar), a dwell click occurs before the user is ready. In T3 the Options window opened at start once; at the next start, with the head moving, it did not. This is the original behaviour. | Not for R1. For Part B: a short pause before the first dwell click after start. |
| Q34 | Found in T3: the click window is "Top docked" by default (original), and it covers the title bars of other windows. "Auto-hide" and "Floating" are already in **Options > Profile options > Click**. (Corrected on 2026-12-02: only in the Linux build. On Windows the options window does not show them. See Q66.) | Not for R1 (Part A keeps the original defaults). For Part B: a docked window that other windows do not cover. |
| Q35 | Found in a code review: the hot key handler searched the hot key by its key (`src/hotkeymanager.cpp`, `HotkeyEventHandler`). When two hot keys have the same key (one of them could not register), the search found the one that is off, and the other one never ran, also after a restart. | **Decided 2026-12-01: fixed.** The handler uses the id that Windows sends, which is the position of the hot key in the list. Built, not tested by a person. |
| Q36 | Found in a code review: when a new hot key is already in use, the hot key stayed off with the new key, but the options window showed it as on with the old key (`src/hotkeymanager.cpp`, `SetHotKeyKeyboardCode`; `src/wconfiguration.cpp`). | **Decided 2026-12-01: fixed.** The hot key goes back to its old key, and the check box shows the real state. Built, not tested by a person. |
| Q37 | Found in a code review: the "Show click window" check box changed the old value instead of using its own value (`src/wconfiguration.cpp`). The Click Window button in the main window changes the same value, so the box and the real state could be different. | **Decided 2026-12-01: fixed.** The check box sets its own value. Built, not tested by a person. |
| Q38 | Found in a code review: when the user closes the last calibration window with Alt+F4, the new speeds stay on, but the window says that Cancel keeps the old settings (`src/cmotioncalibration.cpp`). | **Decided 2026-12-01: fixed.** Each answer other than OK or Repeat restores the old speeds, as in Q9. Built, not tested by a person. |
| Q39 | Found in a code review: the camera settings window opened only once. Its Close button only hides it, and the code did not show it again (`src/viacamcontroller.cpp`, `ShowCameraSettingsDialog`). | **Decided 2026-12-01: fixed.** The window shows again at each use. Built, not tested by a person. |
| Q45 | Found in a code review: on Windows the screen size came from `EnumDisplaySettings`, which gives real pixels, but the program is not DPI aware, so the pointer position and the windows use scaled pixels (`wxutil/mousecontrol.cpp`, `GetScreenSize`). With a display scale above 100%, the wrap of the pointer, the working area and the return of the pointer after a gesture click used a wrong size. | **Decided 2026-12-01: fixed.** The size comes from `GetSystemMetrics`, in the same unit as the pointer position. At 100% nothing changes. Built, not tested by a person: test with a display scale of 125% or 150%. |
| Q46 | Found in a code review: the Linux install (Autotools) did not install the face detector file. Without the OpenCV data package of the system, face tracking did not start (`doc/Makefile.am`). | **Decided 2026-12-01: fixed.** The Linux install puts the file in the data folder, as the Windows build does. Not tested: no Autotools install was run. |
| Q47 | Found in a code review: on a Linux system where `unsigned long` has 32 bits, the millisecond count wrapped every 71 minutes and jumped back, so a running dwell wait could end at once (`wxutil/timeutil.cpp`). | **Decided 2026-12-01: fixed.** The count is calculated so that it wraps only at 2^32 ms, as on Windows. The result is the same on 64 bits. Built, not tested by a person. |
| Q48 | The CI installer step copies named files and files with chosen extensions, so a run-time file can be left out with no error (as with `THANKS`, Q29). | **Decided 2026-12-01: fixed.** CI checks the installer folder against the source data, resources and help files, and fails if one is missing. |
| Q55 | Found while checking the security of R1: when the on-screen keyboard does not start, an original message on Windows tells the user to disable User Account Control (UAC) (`src/viacamcontroller.cpp`, `OpenOnScreenKeyboard`). That is unsafe advice, and the users of a head mouse can trust it. | **Decided 2026-12-01: fixed.** The message now says only to try another on-screen keyboard program. The new text is in English only until translators add it. The real cause (Windows blocks input from a normal program into windows of a higher level) needs `uiAccess` and a signed program: for R2. Built, not tested by a person. |
| Q57 | The standard buttons ("OK", "Cancel", "Yes", "No") are in English in every language, because the build did not have the translations of wxWidgets itself (A4). | **Decided 2026-12-01: fixed.** The 15 wxWidgets catalogs for our languages (wxWidgets 3.3.3) are in `po/wxstd/`, and the Windows build compiles them to `wxstd.mo` next to `eviacam.mo`. The program already loads that catalog. wxWidgets has no catalog for Asturian, Hebrew and Occitan. Built, not tested by a person: T3 section 7. |
| Q58 | Nine texts that OpenViacam added or changed (the wizard, the tracker error, the keyboard message, the About box) were in no `.po` file, so they showed in English in every language, and translators could not translate them. | **Decided 2026-12-01:** the texts are in `po/eviacam.pot` and in each `po/<lang>.po`, each with a machine draft marked "fuzzy". A fuzzy draft is not shown: the program shows English until a native speaker checks it and removes the mark. The maintainer checks Italian. The other languages wait for translators on a Weblate project (Hosted Weblate, free "Libre" plan for public free-software projects; the maintainer applies). |
| Q56 | The installer of R1 is not signed. How can a user see that a download is the real one, and not a changed copy? | **Decided 2026-12-01:** the R1 release page gives the SHA-256 of each file and says that GitHub is the only download place. The Windows CI also makes a GitHub build attestation (`actions/attest` v4.2.2) for the installer and `eviacam.exe`, not for pull requests: a signed statement that our workflow built the file from a given commit. Anyone can check it with `gh attestation verify <file> -R LordBlacksun/openviacam`. Code signing follows in R2 (SignPath Foundation). |
| Q59 | Found in the bug pass before R1 (2026-12-02): the Linux Autotools build with `./configure --enable-updates-check` does not compile. `src/wwizard.cpp` and `src/wwizardmanager.cpp` include `wwizard.h` before `config.h`, so the members of `WizardPage4` in `#if defined(ENABLE_UPDATES_CHECK)` are not in the class, and the code that uses them fails. The CMake build gives the macro on the command line, so the Windows build and R1 are not affected. | **Decided 2026-12-02: fix after R1. Fixed 2026-12-02:** `wwizard.h` includes `config.h`. Tested in Ubuntu 26.10 with `./configure --enable-updates-check`: before the fix, `wwizard.cpp` failed with four errors; after it, `wwizard.cpp` and `wwizardmanager.cpp` compile. The full build still stops at the guard in `checkupdates.cpp`, because the update check needs wxWidgets 3.3 and Ubuntu 26.10 has 3.2. That guard is correct. |
| Q60 | Found in the bug pass before R1 (2026-12-02), on the release side: (1) `gh attestation verify` without `--source-ref` also accepts a build of `develop` or of a `claude/` branch; (2) the zip has no attestation of its own; (3) eViacam 2.1.4 has no `AppId`, so the OpenViacam installer does not replace it, and both stay installed; (4) when a second install clears the box "Start OpenViacam when a user signs in", the `Run` value of the first install stays (Inno Setup does not remove the entries of a task that is not selected); (5) nothing checks that the tag is the same as the program version; (6) the example in the installer comment said 2.1.4. Also: the maintainer's PC uses a display scale of 150%, so T3 ran at 150%. A test on that PC (2026-12-02) showed that `GetCursorInfo` and `GetSystemMetrics` give the same scaled unit in a program that is not DPI aware, so the premise of Q45 is correct. | **Decided 2026-12-02: fixed in the text.** `RELEASE-R1.md` and the release page: `--source-ref refs/heads/main` (tested: a build of `develop` is refused), a note for the zip, "uninstall Enable Viacam 2.1.4 first", a known limit for the start at sign-in, a version check before the tag, and a true statement about display scaling. The installer comment says `x.y.z`. A fix of (4) in the installer code can follow after R1. |
| Q61 | From the feature list (F1, 2026-12-02): in 2.2.0, when the tracker stops after an error, or the camera stops giving pictures, the pointer does not move and the message asks the user to restart the program. A user who has only a head mouse cannot do that alone. Should Part A try again by itself (start the tracker again, open the camera again), as a fix in a 2.2.1? | **Decided 2026-12-02: yes, in 2.2.1. Fixed:** two AI agents made the two halves (camera: Claude Opus 5.5; tracker: Claude Sonnet 5.5), and the lead checked and joined them. (1) The camera: when no frame comes for 2 s (5 s after an open), the capture thread closes the camera and opens it again, then tries every 2 s until frames come back. When the camera does not open at start, the program does not end; it tries again in the same way. (2) The tracker: after an error, it resets and tries again after 0.5 s. It stops, with the old message once, only when errors continue for 30 s with no quiet time of 10 s. A new frame size after an open is not an error. No new texts, and no message box while the program recovers, because a user with only a head mouse cannot click it. Built on Windows and Linux, not tested by a person. Limits: see Q62. |
| Q62 | Limits of the F1 fix (2026-12-02): (1) when Windows lists no camera at the start of the program (for example a USB camera that is not ready at sign-in), the program still shows "Not detected any camera. Aborting" and ends; (2) if a camera driver call stops and does not return (possibly after sleep), nothing can recover it, and the exit of the program can wait for it (this was so in 2.2.0 too); on Linux, one camera read can wait about 10 s, so recovery and exit can be slow there; (3) the program opens the camera again by its number in the list of the start, so with two or more cameras, a change of the list can make the open fail, or open another camera. (4) Since 2.2.2 (upstream #10), the camera settings open the property page of the driver, in a thread of OpenCV. If the camera is lost while this page is open, the recovery closes the camera, and the thread of the page can use the closed device and stop the program (OpenCV 4.14.0, `cap_dshow.cpp`, lines 1695 to 1736: the close does not wait for open pages). This needs two rare events at the same time. | Not decided. (1) needs a program that starts with no camera and waits for one: a larger change, better in Part B (B3). (3) needs a new camera list and a match by the stable ID (A6) at each open. Test (2) in T3, then decide. (4) needs a change in OpenCV, or no recovery while the page is open (worse for a user who is alone); keep it as a known limit. |
| Q63 | From the check of the sources for the Linux path (2026-12-02): sway, labwc, Hyprland and niri accept the Wayland protocols `wlr-virtual-pointer-unstable-v1` and `virtual-keyboard-unstable-v1` from a normal program, with no root, no udev rule and no dialog. The plan selects `uinput` for these compositors, which needs a udev rule and gives the program input to the whole system. Use the wlr protocols in place of `uinput`? | Recommendation: yes. The third backend becomes the wlr protocols. On these compositors every normal program can already use them, so OpenViacam adds no new right. `uinput` stays only as an opt-in for a compositor that has neither the portal nor the wlr protocols. Not decided. |
| Q64 | From the same check: on Wayland, the program cannot read the position of the pointer, but it reads it at each frame (working area, "wrap pointer", absolute mode, click bar). Each Wayland backend must keep its own copy of the position and send only absolute moves. When a second person moves a real mouse, the copy is wrong, and the next head movement moves the pointer back to the old place. | Recommendation: accept this as a known limit of 2.3.0, and write it in the guide. At start, the backend puts the pointer at the centre of the screen, so the copy is correct. Not decided. |
| Q65 | From the same check: the COSMIC desktop has `ConnectToEIS` in its portal since `epoch-1.7.0`. The plan lists only GNOME and KDE for the portal backend. Add COSMIC? | Recommendation: yes. It is the same code as GNOME and KDE. Test it in step 1 if a COSMIC live image is available. Not decided. |
| Q66 | Found while drafting the answer to upstream #31 (2026-12-02): on Windows a person cannot move the click bar or turn on "Auto-hide". The options window shows these two choices only in the Linux build (`#if defined(__WXGTK__)`, `src/wconfiguration.cpp`, about line 571). The Windows program still reads the saved value `location` (0 floating horizontal, 1 floating vertical, 2 top, 3 bottom, 4 left, 5 right) and `autohide` from `HKCU\Software\eviacam\settings\default\pointerAction\dwellclick\clickWindow`, and the Windows bar code has docking (`SHAppBarMessage`, `wxutil/wxappbar.cpp`). The original author probably hid the choices on Windows for a reason that is not written. A user who cannot reach the top of the screen (#31) needs this. Show the two choices on Windows? | Recommendation: test first. The maintainer closes the program, sets `location` to 3 (bottom), starts the program, and then tries 0 and 5. If the bar works in each place, show the two choices on Windows in a 2.2.x (a small change to the `#if defined(__WXGTK__)` blocks of `src/wconfiguration.cpp`; built, then tested). If it fails, keep them hidden and write the reason here. Not decided. |
| Q67 | Found while drafting the SignPath application (2026-12-02), for R2: (1) SignPath Foundation requires the product name and the version in every signed file, but `eviacam.exe` has no `VERSIONINFO` (`src/gui.rc`); its product name and version are empty. (2) `uiAccess` (F2) works only for a signed program in a protected folder, such as Program Files. The installer installs for one user by default (`PrivilegesRequired=lowest`, in `%LOCALAPPDATA%\Programs`), which is not protected. | Recommendation: (1) add a `VERSIONINFO` with the name OpenViacam and the version from CMake, before the application. (2) Check at R2 what Windows does with a `uiAccess` program in an unprotected folder. It probably refuses to start it ("A referral was returned from the server"; not tested). If so, one program with `uiAccess` breaks every per-user install, and the installer needs a second program, or the all-users install only. Decide at R2. (1) is done in 2.2.3 (2026-12-03, `cmake/versioninfo.rc.in`). (2) is not decided. |

Reviewed with no change: translations are found also when the program starts at
sign-in with another working folder (wxWidgets also searches the folder of the
program); the camera list is read once at start, so a camera plugged in during
the start can change the numbers (very short window); and a USB camera with no
serial number gets a new ID on another USB port. Then the program finds it by
its name, or shows the camera list (test this in T3 for A6).

## Estimate

These are estimates, not promises. A "session" is one working session with an
AI assistant.

| Work | Sessions |
|---|---|
| Part A to R1 (A2 to A7, Gate P) | 3 to 5 |
| A8 and R2 (signing, `winget`) | 1 to 2, plus the wait for SignPath |
| Part B to B4 (a program that can replace Part A) | 6 to 10 |
| Part B to 1.0 (B5 to B9) | 6 to 10, plus time with testers |

## Rules for all steps

- Real users must test. The maintainers do not use a head mouse every day, so
  their own tests are not enough.
- Setup must be easy for a carer or a therapist, not only for the user.
- Use the latest stable version of each language, runtime and tool. Look up the
  version from its source, at the time of the work. Write each exception in
  `DECISIONS.md` with the condition that ends it.
- A build with no errors is not a test.
