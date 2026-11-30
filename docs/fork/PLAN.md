# OpenViacam: plan

Written 2026-11-30, from a survey of the original code at upstream commit
`a4032ed` (eViacam 2.1.4 plus later fixes).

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
| Camera input | `creavision/` | DirectShow (`videoInput.cpp`) on Windows, V4L2 on Linux. |
| Build | `configure.ac`, `*.vcxproj` | Autotools on Linux, Visual Studio 2013 (Win32 only) on Windows. |
| Update check | `src/checkupdates.cpp` | Plain HTTP to `eviacam.crea-si.com` at each start. |

## Main problems

1. **The tracker drifts.** The face detector is from 2001. After detection, the
   tracker follows texture points with no outlier removal. Motion is relative only.
2. **No Wayland.** On most current Linux desktops the pointer does not move.
3. **No 64-bit Windows build**, and the build system is old.
4. **The Windows camera layer is old**: wrong camera with more than one webcam, no
   virtual cameras, no 60 fps, freezes.
5. **Plain HTTP update check. No CI. No tests.**

## Part A: preserve the original (C++)

| Step | Work | Done when |
|---|---|---|
| A1 | CMake + vcpkg build on Windows x64, with current OpenCV and wxWidgets. No change to logic. | It builds, and it moves the pointer with a real webcam. |
| A2 | CI on GitHub Actions for the Windows build. | CI is green on each pull request. |
| A3 | Remove the plain-HTTP update check, or move it to HTTPS and GitHub Releases. | No plain-HTTP request at start. |
| A4 | Fix the camera list: stable device IDs, virtual cameras. | Two cameras are listed and opened correctly. |
| A5 | Installer for Windows x64. First public release. | A person who does not build software can install it. |

Status: A1 is done (2026-11-30). It builds, and the maintainer moved the pointer
with a real webcam. A finding from that test: the first run must show clearly how
to click (dwell click: keep the pointer still). A2 is next.

## Part B: new software (Rust)

| Step | Work | Done when |
|---|---|---|
| B0 | Record test videos of head movement, including involuntary movement. Run them through the Part A program to get reference numbers. | A video set and reference numbers exist. |
| B1 | Skeleton: camera input, mouse output (`SendInput`, `uinput`), settings. | The pointer moves with a simple tracker. |
| B2 | Face landmark model (ONNX) and head pose. One Euro filter. Tremor dead zone. | On the test videos: less jitter and no drift, against the reference. |
| B3 | Port the pointer feel, dwell click, gestures and the click bar. | Same behaviour as the original on the test videos. |
| B4 | Absolute mode. New click methods from landmarks (long blink, mouth open). | A user can click without dwell. |
| B5 | Linux on Wayland through `uinput`. | The pointer moves on GNOME on Wayland. |

## Rules for all steps

- Real users must test. The maintainers do not use a head mouse every day, so
  their own tests are not enough.
- Setup must be easy for a carer or a therapist, not only for the user.
- Use the latest stable version of each language, runtime and tool. Look up the
  version from its source, at the time of the work.
