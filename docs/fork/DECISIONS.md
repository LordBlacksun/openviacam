# OpenViacam: decisions

Each decision has a number, a date and its reasons. A later decision can replace an
earlier one; it then says which.

## D1. Purpose (2026-11-30)

OpenViacam is for other people who need a head mouse. The maintainer does not use
it himself. The audience is small, and that is accepted.

Consequence: real users must test each release, and setup must be easy for a
carer or a therapist.

## D2. Name (2026-11-30)

The fork is called **OpenViacam**.

Reasons:
- It shows the lineage, so people who know eViacam can find it.
- It does not use the original product name (eViacam, Enable Viacam), and it does
  not copy the original author's naming pattern (a letter before "Viacam", as in
  eViacam and sViacam). So nobody takes it for an official release.
- "Open" plus the old name is a known pattern for revived software.

## D3. Two parts: preserve in C++, then improve in Rust (2026-11-30)

Part A makes the original C++ program build and install again, with as few changes
as possible. Part B is new software in Rust.

Reasons:
- Current users need a working 64-bit Windows build soon.
- The Part A program is the reference for Part B's tests: the same recorded videos
  go through both, and the results are compared with numbers.
- Most of Part B is new code anyway (new tracker, new camera and mouse layers). The
  logic to port (pointer feel, clicks, click bar) is small.
- Rust: Cargo makes builds repeatable, which prevents the build rot that stopped
  eViacam. Memory safety matters for a program that controls the mouse all day.
  Rust interface libraries can expose the interface to assistive tools through
  AccessKit.
- Not Zig: it has no 1.0 release yet, and it has no mature libraries for cameras,
  face models or accessible interfaces.

## D4. Licence (2026-11-30)

GPL-3.0-or-later, the same as the original. All original copyright lines stay.
Part B takes logic from the original, so it is a derived work and has the same
licence.

## D5. Private first, public later (2026-11-30)

The repository is private until step A1 works: it builds and it moves the pointer.
Then it becomes public, after a check that no private content is in it.

Reason: a public repository that does not build gives users nothing.

## D6. Branches (2026-11-30)

- `develop`: the integration branch. Pull requests go here.
- `main`: releases. `develop` goes into `main` at a release.
- `master`: the original eViacam code from upstream, unchanged.

## D7. Windows build: CMake, vcpkg, static (2026-11-30)

The Windows build (step A1) uses CMake with vcpkg in manifest mode
(`vcpkg.json`), the triplet `x64-windows-static`, and the Visual Studio 2026
compiler. The result is one `eviacam.exe` with no separate DLLs.

The executable keeps its original name `eviacam.exe` in Part A, so that the
original code (for example the autostart code) works without change.

**Exception to "latest stable" (written as the rule requires):**

| Dependency | Latest stable upstream | Used | Reason | The exception ends when |
|---|---|---|---|---|
| OpenCV | 5.1.0 (2026-11-06) | 4.14.0 | vcpkg has no OpenCV 5 port yet. | vcpkg publishes an `opencv5` port. Then the build moves to it. |
| wxWidgets | 3.3.4 (2026-10-10) | 3.3.3 | The vcpkg port is at 3.3.3. | The vcpkg port reaches 3.3.4 or later. |
| CMake | 4.5.1 (2026-11-19) | 4.3.1 | The version inside Visual Studio Build Tools 2026. | Visual Studio updates it, or CI pins a newer one. |

## D8. Pull requests are for outside contributors (2026-11-30)

The maintainer's own work does not use pull requests. It goes from a work branch
into `develop` by fast-forward, when the maintainer says so. Outside contributors
open a pull request to `develop`, as D6 and `CONTRIBUTING.md` say.

The maintainer's words: "the PRs are only for people who want to contribute."

Pull request #1 (step A1) was open before this decision. It stays as it is.

## D9. Simple documents in Simplified Technical English (2026-11-30)

All documents are very simple and use ASD-STE100 Simplified Technical English:
the README, the contributing guide, the plan, the decisions and the user help.

Reasons: many readers do not have English as their first language, and some are
carers or therapists, not software people. Short, clear sentences help them all.

## D10. A secure update method (2026-11-30)

The maintainer wants a secure update method, not the removal of the update check.

The original check used plain HTTP to a server of the original author. It is
already off: the CMake build does not compile it, and the Autotools build compiles
it only with `--enable-updates-check`. It stays off.

The new method has two stages:

1. **Notify only (step A3).** The program asks the GitHub Releases API for this
   repository, over HTTPS only. The operating system checks the certificate. If a
   newer version exists, the program shows a message with a link to the release
   page. It does not download or run anything.
2. **Download (after code signing, release R2).** The program can download the
   installer. It runs the installer only if two checks pass: the SHA-256 of the
   file agrees with the release, and the Authenticode signature is valid and names
   the expected publisher. If one check fails, nothing runs.

`winget` is a second secure way to update.

Privacy: each check tells GitHub the IP address of the user. So the check is off
until the user says yes. The first-run wizard asks.

## D11. How the software reaches users (2026-11-30)

Three channels, in this order:

1. **Part A: the Inno Setup installer** (`OpenViacam-<version>-windows-x64-setup.exe`,
   made by CI), and a zip file, on GitHub Releases. Part A changes as little as
   possible, so it keeps this simple, classic installer.
2. **`winget`**, from release R2, when the installer is signed. A `winget` entry
   only points to the installer and its SHA-256, so the language of the program
   does not matter.
3. **Part B: Velopack** (stable 1.2.161 on 2026-11-30; MIT licence; its core is in
   Rust and it has an official Rust crate). It installs with one click and updates
   in the background, and it checks the signature of each update. This gives the
   second stage of D10 (secure download and install) without new code of our own.
   It replaces the Inno installer when Part B replaces Part A.

**Microsoft Store: only after a test.** The Store is the easiest channel for a carer:
no administrator prompt, no warning from Windows, automatic updates, and the Store
signs the package. But a head mouse must move the pointer over every window,
also administrator windows and the Windows security prompt (UAC). On Windows this
needs the `uiAccess` permission, and Store packages can limit it. A head mouse that
stops at a security prompt is not acceptable. So the Store comes only if a test
shows that the packaged program can use the pointer at a UAC prompt.

Reason for the order: Part A must reach users soon and simply. Part B gets the
modern channel, with secure updates.

## D12. Two fixes to "wrap pointer" in Part A (2026-11-30)

The maintainer decided to fix two bugs of the original program (plan questions Q6
and Q7), in the C++ program and in the Rust port. "Wrap pointer" moves the pointer
to the opposite edge when it goes past an edge. It is off by default.

1. **Q6.** On the left and top edges, the rest of the movement after the wrap had
   the wrong sign. The pointer went too far, by two times its distance from the
   edge.
2. **Q7.** At a corner, a movement crosses two edges. The second wrap used the old
   position of the first axis, so it undid the first wrap.

Reason: users of the current program meet these bugs, and each fix is small. Part A
changes as little as possible, but a clear bug that users meet is a reason to
change it.

The Rust port had copied the old behaviour and marked it `ODD:`. With this
decision, the port follows the fixed C++ code. The tests show the new values.

## D13. `develop` is the default branch until the first release (2026-11-30)

On GitHub, the default branch is `develop`, not `main`. D6 does not change: `main`
gets only releases.

Reason: before the first release, `main` shows an old state of the project. With
`develop` as the default, a visitor sees the current README, plan and status.

**This ends when** release R1 goes into `main`. Then the default branch is `main`
again.

**Ended 2026-12-02.** Release 2.2.0 (R1) is on `main`, and the default branch is
`main` again.

## D14. The questions from the code review, Q8 to Q22 (2026-11-30)

The maintainer accepted the recommendation of each question in the plan.

1. **Fixed in Part A (C++):** Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17 and
   Q22. Each fix is small. Each has a comment `OpenViacam (Qn)` in the code and a
   line in `CHANGES.md`.
2. **Changed in Part B only:** Q20. The Rust dwell click now compares the
   tolerance with the distance from the place where the countdown started, not
   with the movement of one frame. Part A keeps the old rule, because its users
   know how it feels. This is an exception to the rule that the Rust port gives
   the same results as the C++ code. The places in the port have a comment
   `Q20 (D14)`.
3. **Q22 in both:** with a dwell time of 0, the progress is 100%. The C++ code
   divided 0 by 0 there.
4. **No change:** Q18 and Q19.
5. **Still open:** Q21. Ask a user of a head mouse first.

Two findings were different when we checked them again:

- **Q8.** On Windows, the last page of the wizard has no "start with Windows"
  box. That box is only in the Linux build. The box with the defect is "Enable
  eViacam at startup" (start with the pointer control on).
- **Q11.** When a camera read fails, OpenCV 4.14.0 empties the frame, so the
  capture loop waits. The loop used an old frame with no pause only when the
  camera was not open. The fix covers both cases.

Reason: the review found these defects, and the recommendations keep Part A
small. Only the maintainer can test with a real webcam, so each fix is "built,
not tested" until he does.

## D15. The gettext files are from gettext 0.21 (2026-11-30)

`configure.ac` asks for gettext 0.21 (`AM_GNU_GETTEXT_VERSION([0.21])`), and the
files in `po/` are from that version. This is an exception to the rule "latest
stable versions": newer gettext exists (Ubuntu 26.10 has 1.0).

Reason: `autopoint` cannot install the files of a version that is newer than its
own. With 0.23, it stops on Ubuntu 24.04 LTS and Debian 12, which have gettext
0.21. Newer gettext accepts the 0.21 files. On 2026-11-30 the full Autotools
build passed on Ubuntu 26.10 (gettext 1.0), Ubuntu 24.04 and Debian 12, and it
changed no file in Git.

**This ends when** OpenViacam stops support for Ubuntu 24.04 LTS and Debian 12.
Then use the oldest gettext of the Linux releases that are still supported.

## D16. R1 is a normal release with a numeric tag (2026-12-01)

R1 goes on GitHub Releases as a normal release, not marked "pre-release". Its
tag has digits and dots only, for example `v2.2.0`. Its title and notes say that
it is a preview.

Reason: the update check (A3) asks GitHub for the latest release
(`/releases/latest`). GitHub never gives a pre-release there, and the check
reads only a tag of digits and dots. A pre-release, or a tag such as
`v2.2.0-preview.1`, is never shown to users as an update (Q23).

## D17. Q21 and Q28: no change (2026-12-01)

The maintainer accepted the recommendations.

1. **Q21 ("easy stop" on each axis):** no change until a user of a head mouse is
   asked. The change would make the feel of the pointer different, and the
   original author can have made it so on purpose. Ask the testers in T4.
2. **Q28 (`assert(false)` in `CAutostart::IsEnabled` on Windows):** no change.
   Nothing on Windows calls the function, and Part A changes as little as
   possible.

Q24 to Q27 are still open.

## D18. Q24 to Q27: no change (2026-12-01)

The maintainer accepted the recommendations. Each one is "no change", because
Part A changes as little as possible and each effect is small.

1. **Q24:** a GitHub rate limit gives the general error message of the update
   check. The check runs only at start (when the user turned it on) and from the
   menu, so a rate limit is unlikely.
2. **Q25:** a per-user install and an install for all users can be on one PC at
   the same time. If a tester meets this, write it in the release notes.
3. **Q26:** when the user closes a check from the menu before the answer comes,
   the window can stop for up to 20 seconds. This occurs only with a slow network.
4. **Q27:** each check from the menu keeps one closed dialog in memory until exit.

All questions from the review before R1 (Q23 to Q28) are now decided (D16, D17,
D18).

## D19. The version of R1 is 2.2.0 (2026-12-02)

R1 has the version 2.2.0, and its tag is `v2.2.0`. The maintainer accepted the
recommendation.

Reason: the last original release is eViacam 2.1.4 (2019). R1 adds new
features (the installer, the update check, the click help in the wizard), so the
second number goes up. The first number stays, because R1 is the same program
with the same settings. The version is in three files: `vcpkg.json`,
`CMakeLists.txt` and `configure.ac`. CI checks that the three agree.

## D20. No trackers on the website, and no "preview" label (2026-12-02)

1. **No trackers.** The website (openviacam.org) has no cookies, no analytics
   and no trackers, and it needs no cookie banner. The maintainer decided this.

   Reasons: under EU law, analytics such as Google Analytics need the consent of
   the visitor first, and thus a cookie banner. A cookie banner covers the page
   and has small buttons, so it is an obstacle for a person who moves the
   pointer with the head. The number that matters (the downloads) comes from
   GitHub with no tracking. If statistics are ever necessary, use only a tool
   with no cookies and no personal data, and decide again first.
2. **No "preview" label.** The website, the README and new releases no longer
   say "preview". The maintainer decided this. They still say, in calm words,
   that a person who relies on a head mouse every day must try OpenViacam beside
   the current solution first, because no daily user has tested it yet. Each
   release still says which tests it passed (PLAN, "How we test").

## D21. The logo of OpenViacam (2026-12-02)

OpenViacam has its own logo. The maintainer accepted the design.

- **The mark:** the grey lens ring of the original Enable Viacam logo is the "O".
  Inside it, a "V" in the red of the original "e" (`#C50808`). The pointer of
  the original is on the edge of the ring. Thus the mark says "OV" and shows its
  origin.
- **A small version** with no pointer, for 16 and 32 pixels (the favicon).
- **The word:** "OpenViacam" in Ubuntu Sans Bold, with a red "V". For dark
  backgrounds, the word is light and the red is `#FF5A5A`, because `#C50808` has
  a contrast of only 3.1:1 on dark. Both reds have about 6.2:1.
- Flat shapes, no gradients, so that the mark is clear at small sizes.
- The icon of the program does not change for now (Part A changes as little as
  possible). (Changed by D22.)

## D22. One complete release with the OpenViacam name (2026-12-03)

The maintainer's test of 2.2.3 found the old name and logo in more places than
the texts: the wizard picture, the icons, the website link in the About box,
and the help pages. He decided:

1. **A release is complete.** A user who installs OpenViacam sees OpenViacam
   everywhere. We do not release small patches, one for each small gap. We
   find all the gaps first, fix them in one version, test once, and release
   once.
2. **2.2.3 has the OpenViacam name and logo in the whole program.** The
   program icon, the window and tray icons, and the first page of the wizard
   use the D21 logo. "Visit website" in the About box opens `openviacam.org`;
   the name "Enable Viacam" in the "Based on" section links to the original
   website. The help pages in six languages say OpenViacam, link to
   `openviacam.org`, and say that OpenViacam is based on Enable Viacam. The
   Linux menu entry is OpenViacam. This changes the last line of D21.
3. **What stays:** the original logo, copyright, donation link and thanks in
   the About box; the copyright line of the original author in the help pages;
   the file names (`eviacam.exe` and the names of the original files), so that
   the start at sign-in, updates and the camera permission keep working.
4. **The publisher name** is "OpenViacam contributors" in the installer and in
   the version information of the program.
5. **The help screenshots are made again** for all six languages (137
   pictures), from the current program on Windows. The old ones show the
   old name, the old look, and a real person and camera. The camera picture is
   the public-domain portrait in `tools/bench/data/face.jpg`, shown through a
   virtual camera, so that no private picture or device name is in the help.
   Where a new screenshot shows that the help text is wrong, the text is
   corrected too. 2.2.3 waits for this work.
