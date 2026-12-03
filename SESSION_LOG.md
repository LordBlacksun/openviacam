# OpenViacam: session log

*Newest entry at top. Each entry has a date and time from the shell, and a signature.
Do not change or delete old entries: a correction is a new entry. If this log and the
project board do not agree, the board is correct.*

## 2026-12-03T22:49:13+01:00 — the test of 2.2.3, the version information, and the OpenViacam name in the whole program (D22)

**Context.** The maintainer tested the CI build of 2.2.3. The texts were
correct, but Windows and other programs still showed the program as
"eviacam", and the wizard picture, the icons, the website link in the About
box and the help pages still showed the old name. He decided that a release
goes out complete (D22): fix every gap in 2.2.3, test once, release once.
From this session, the maintainer signs his commits with his PGP key.

**Done.**
- `76dfd24` (on `develop`, pushed, signed): a `VERSIONINFO` block for
  `eviacam.exe` (Q67, part 1), from `cmake/versioninfo.rc.in`. The name is
  OpenViacam and the version comes from CMake.
- On the branch `claude/brand-2.2.3` (D22): new icons and pictures from the
  D21 logo, made by `tools/branding/make-images.ps1`; the program, window,
  tray and options icons; the wizard picture; "Visit website" in the About
  box opens `openviacam.org`, and the name "Enable Viacam" links to the
  original website; the help pages in six languages say OpenViacam, link to
  `openviacam.org` in place of `http://viacam.org`, and say that OpenViacam is
  based on Enable Viacam (the original copyright lines stay); the Linux menu
  entry; the installer icon and publisher link; the publisher name
  "OpenViacam contributors" everywhere. D22 and `CHANGES.md` record it.
- The two merged branches of the session before were already deleted.

**Verified.**
- `gh attestation verify` for the CI installers of `a8a2412` and `76dfd24`:
  built by `build-windows.yml` on `develop`, at those commits.
- The CI build of `76dfd24` installed: the maintainer saw "OpenViacam" in Task
  Manager and in a camera access alert (with the file name `eviacam.exe`).
- GitHub shows `76dfd24` as Verified (signature valid).
- The local build of `claude/brand-2.2.3` (exit 0, no warnings): the exe has
  the new icon and the version information; the new pictures are next to it.

**Not tested.** The branch `claude/brand-2.2.3` with a webcam. The eight test
steps on any 2.2.3 build: the maintainer has not given the result.

### State

`develop` = `76dfd24` (pushed). `main` = `7e00c00`. The latest published
release is `v2.2.0`. The 2.2.2 draft is not to be published. The branch
`claude/brand-2.2.3` holds the D22 work and this entry. The help screenshots
(D22 point 5) are not done, so 2.2.3 is not ready. The branch
`claude/versioninfo` is merged and remains until the maintainer's word.

### Brief

OpenViacam 2.2.3 now gives Windows its name and version (`76dfd24`, the
first signed commit). The maintainer's test found the old brand in the
icons, the wizard, the About website link and the help, and he decided on one
complete release (D22). All of it is fixed on `claude/brand-2.2.3`, except
the 137 help screenshots, which will be made again in six languages with a
virtual camera. Next: the screenshots, then one build, one full test and
the 2.2.3 release.

### Next (open ends)

- D22 point 5: new help screenshots for six languages. The maintainer sets up
  the virtual camera with the portrait; the model sets each language, opens
  each window and captures it. Correct the help text where a screenshot shows
  it is wrong (for example, start at sign-in on Windows).
- Then `claude/brand-2.2.3` into `develop`, one CI build, the full test (the
  eight steps, plus the icons, the About links, the wizard and a help page).
- Then `main`, a signed tag `v2.2.3` made locally, the draft release, publish.
  The release notes say "a display scale above 100%", not one value.
- Delete the 2.2.2 draft and the merged branches, at the maintainer's word.
- From before: Q63 to Q67, the Part B proposal (outside the repository), the
  notes to the original author and the APPC, SignPath, Weblate.

slug: viacam
hash: the commit that adds this entry, on `claude/brand-2.2.3`
signed: Claude Opus 5.5 (closer)

## 2026-12-02T18:54:49+01:00 — the Linux input check (Q63 to Q67), the first test of 2.2.2, and the 2.2.3 name fix

**Context.** While the maintainer was away, an approved plan of unattended
work: the Linux input research, and drafts outside the repository. When he
came back, he installed 2.2.2 for the webcam test. A message box said
"eViacam warning", and he chose a fix as version 2.2.3.

**Done.**
- `6c3ca10`: the check of the sources for the Linux path (GNOME 45, KDE Plasma
  6.1, COSMIC epoch-1.7.0, sway, labwc, Hyprland, niri), questions Q63 to Q67,
  and corrections to the #31 triage and Q34 (the click bar choices exist only
  in the Linux build, Q66).
- Drafts outside the repository: answers to upstream #31 and #43, and the
  SignPath Foundation application (the gaps are VERSIONINFO in `eviacam.exe`
  and the "Code signing policy" text; Q67). Nothing posted or sent.
- 2.2.2 installed on the maintainer's PC from the draft (attestation valid).
- `9d4858c`: all the program texts that named eViacam or Enable Viacam say
  OpenViacam (Q32): six message box titles and 14 texts. In the 18 languages
  only the name changed, and the translations that read "Enable" as a verb
  were written again (ar, el, fr, he, it, lt, pt_BR, ru). Version 2.2.3.
- `develop` fast-forwarded to `6c3ca10`, then to `9d4858c`, and pushed, at the
  maintainer's word.

**Verified.** The Windows build of `9d4858c` (exit 0); the exe holds 2.2.3 and
the new texts, and none of the replaced texts; `msgfmt --check` passes for
all 18 `.po` files.

**Not tested.** 2.2.3 with a webcam. The Linux build of `9d4858c` runs in the
CI after the push; its result was not read before the close.

### State

`develop` = `9d4858c` before this entry; this entry is committed on `develop`
and pushed at close. `main` = `7e00c00`. The latest published release is
`v2.2.0`. The 2.2.2 draft (target `5091b67`) is not to be published: 2.2.3
replaces it. The branches `claude/linux-research` and `claude/rename-2.2.3`
and their worktrees remain until the maintainer's word.

### Brief

OpenViacam 2.2.3 is on `develop`, not yet released. It puts the OpenViacam
name in every program text and keeps all 18 translations, after the
maintainer's first test of 2.2.2 found a message box with the old name. It
also holds the 2.2.2 work: recovery when the camera or tracker stops, camera
settings on Windows, and the mirror and tracking-mark options. The plan now
has a sourced Linux input path and questions Q63 to Q67. Next: the CI
installer of 2.2.3, the maintainer's webcam test, then `develop` into `main`
and the 2.2.3 release.

### Next (open ends)

- Read the CI result of `9d4858c` (Windows and Linux). Install the CI
  installer, and the maintainer runs the eight test steps again.
- Then `develop` into `main`, a 2.2.3 draft with a corrected release text (the
  2.2.2 text claimed all message boxes said OpenViacam), and the decision on
  the 2.2.2 draft.
- The Q66 registry test of the click bar on Windows; rulings on Q63 to Q67.
- The removal of the two merged branches and worktrees, at the maintainer's
  word.
- From the entry before: the notes to the original author and the APPC, the
  Linux live-USB test, the domain verification email, SignPath, Weblate.

slug: viacam
hash: 9d4858c
signed: Claude Opus 5.5 (closer, all of the session)

## 2026-12-02T13:33:59+01:00 — the 2.2.2 draft (F1, upstream #10, #16, #50), the domain openviacam.org, the issue triage, the Linux path, and the logo

**Context.** After the R1 close, the maintainer asked for the feature list of
Fable 5.2 in the plan, then for F1 by two agents and a new release, the domain,
the open issues of the original project, a Linux test, a website with no
"preview" label and no trackers, and a logo.

**Done.**
- `801a1c5`: the feature list F1 to F7 in the plan (Q61).
- `5525608`: F1 by two Sonnet agents at the maintainer's word (cost stated):
  the capture thread opens a lost camera again, and the tracker starts again
  after an error (Q61, limits in Q62). Version 2.2.1. Its draft release was
  never published and was deleted at the maintainer's word.
- The domain `openviacam.org` is registered (Cloudflare Registrar), with
  DNSSEC, the registrar lock, no public owner data, the domain verified in
  GitHub, the Pages records (DNS only), HTTPS from Let's Encrypt (enforced), one
  CAA record (`letsencrypt.org` only), certificate monitoring, SPF `-all` and
  DMARC `p=reject`. The repository's website link is <https://openviacam.org>.
- The 26 open issues of `cmauri/eviacam` compared with the code (PLAN, "Open
  issues of the original project").
- `36af83b`: two Sonnet agents at the maintainer's word (cost stated) wrote #10
  (the camera settings open the driver's page on Windows) and #16 and #50 (the
  options "Mirror the camera image" and "Show the tracking marks"). The closer
  reviewed and joined them, and added the OpenViacam name in 18 titles (Q32),
  the two texts in 18 languages as fuzzy drafts (Q58), the Linux path in the
  plan, and limit 4 in Q62. Version 2.2.2.
- `1db67fb`: `PO_DEPENDS_ON_POT = no`. The Linux CI failed on `36af83b`
  because the build rewrote 13 `.po` files when the template was newer.
- `5091b67`: no "preview" label, the README with users first, a privacy
  section, no trackers (D20). The repository description changed.
- `7e00c00`: the logo (D21), drawn by hand after the original; the website
  shows it, the README shows the word, and the social preview picture is
  uploaded. The triage row for #35 and #46 is corrected (libwebcam still makes
  the camera list on Linux).
- The 2.2.2 draft release, on `5091b67`, with the installer, the zip and the
  notes. Not published.
- The Linux build of 2.2.1 installed in WSL (Ubuntu 26.04): the program starts
  with no crash and no GTK error. The webcam did not work through `usbipd`
  (USB 3 timeout), and it was given back to Windows.
- At the maintainer's word: the four work branches and their worktrees
  removed.

**Verified.**
- The Windows and the Linux build of `36af83b` (no warnings in changed files);
  `msgfmt --check` for all 18 `.po` files.
- The `.po` fix in WSL from a fresh clone, with the template made newer: 13
  files changed before, 0 after. CI green on `1db67fb`, `5091b67` (`main`, with
  Pages) and `7e00c00`.
- The 2.2.2 files: both attestations verify with `--source-ref
  refs/heads/main` (commit `5091b67`); the SHA-256 values that GitHub stores are
  the same as in the notes; the zip has the same 322 files as 2.2.1.
- The domain from outside: DNS, the certificate (Let's Encrypt, both names),
  the HTTPS redirect, the CAA answer, and the logo files served as
  `image/svg+xml`.

**Not tested.** 2.2.1 and 2.2.2 with a webcam. The program on a Linux PC with a
camera.

### State

`develop` = `main` = `7e00c00` before this entry; this entry is committed on
`develop` and pushed at close. The latest published release is `v2.2.0`. The
2.2.2 draft (target `5091b67`) waits for the maintainer's webcam test. The
website is live at <https://openviacam.org> with HTTPS. Only the branches
`develop`, `main` and `master` remain, with no extra worktrees.

### Brief

OpenViacam 2.2.2 is a draft release: it adds automatic recovery when the camera
or the tracker stops, the camera settings on Windows, and options to mirror the
picture and hide the tracking marks. The website openviacam.org is live with
HTTPS and a full security baseline, a new logo, and no trackers. The plan holds
a triage of the original issues and a Linux path (a real Linux test, then
Wayland input for 2.3.0). Next: the maintainer's webcam test, then publish 2.2.2
and send the notes to the original author and the APPC.

### Next (open ends)

- The webcam test of 2.2.2 (camera lost by Device Manager, the camera
  settings, the mirror, the tracking marks, the titles). Then change the test
  line in the notes, publish, and check **Check for updates** in 2.2.0 and
  2.2.2.
- The notes to the original author and the APPC (drafts outside the
  repository; the APPC address is not found yet).
- A Linux test from a live USB stick with a webcam (PLAN, Linux path step 1).
- The registrant verification email of the domain (within 15 days).
- SignPath, the Weblate project, and the review of the fuzzy drafts.

slug: viacam
hash: 7e00c00
signed: Claude Opus 5.5 (closer, all of the session); Claude Sonnet 5.5 (four agents: F1 camera and tracker, #10, #16 and #50), each change reviewed by the closer

## 2026-12-02T10:31:32+01:00 — release 2.2.0 (R1), a fix for the Linux CI, a bug pass, an AI transparency page, and Q59

*This entry was first written at 10:06:20 and committed in `f494ef9`. It was
corrected before the close of the same session, to add the work after it and
the `slug:` and `hash:` lines.*

**Context.** OpenViacam started by itself at the PC's start (T3 9.1). The
maintainer asked to uninstall it, then to do the release, with a short bug pass
by one Sonnet and one Opus agent before it, and an AI transparency page. After
the release: a check for personal data, the cleanup of old branches, the About
box, Q59, and a choice of domain name.

**Done.**
- T3 section 9 (`fe00470`): the uninstaller (the command that Settings runs)
  ended with code 0, and a check of 12 places found nothing left (`Run` value,
  uninstall keys, folders, shortcuts, process). The maintainer chose not to sign
  out again; a check of all sign-in start places (`Run`, `RunOnce`, Startup
  folder, scheduled tasks) replaced step 9.3. T3 is complete for R1.
- The Linux CI failed on some runs since `ac3a2aa` ("the build changes no
  tracked file"). The cause: 15 `.po` files were not in `msgmerge` form, and
  the build merged a random set of them, as the file times decided. `f7a231c`
  merged all 18 files once with gettext 1.0 in the CI image. Tested in that
  image: `msgmerge` then changes 0 of 18 files, and each language has the same
  number of translated, fuzzy and untranslated texts.
- A bug pass at the maintainer's word, with the cost stated and confirmed: one
  Opus agent read the C++ changes and one Sonnet agent the build and release
  side, both read-only. The lead checked each of the nine findings against the
  code. No high-severity fault. The Opus finding on Q45 (pointer units at a
  display scale above 100%) was refuted by a test on the maintainer's PC (150%):
  `GetCursorInfo` gives scaled pixels, the same unit as `GetSystemMetrics`. One
  Sonnet finding was rejected (a cancelled build on `main` is correct). Text
  fixes in `d220268` (Q60); a Linux build fault with `--enable-updates-check`
  recorded for after R1 (Q59).
- `0e6f428`: `.github/AI-TRANSPARENCY.md`, linked from the README and the
  release page. All 46 fork commits up to R1 name the AI model (Opus 5.5 in 46,
  Sonnet 5.5 in 7); two of them (`bf138ce`, `66c1f67`) have the lines with no
  empty line before them, so Git's trailer parser misses them.
- R1 at the maintainer's word for each step: `main` = `d220268`, then
  `0e6f428`; the release `v2.2.0` on `d220268`, made as a draft, checked by the
  maintainer, then published. GitHub Pages switched on (source: GitHub
  Actions); the `github-pages` environment now accepts only `main`. The default
  branch is `main` (D13 ended). `f494ef9` made the README, CONTRIBUTING,
  CLAUDE.md, DECISIONS.md and PLAN.md current.
- A check for personal data after the release: none of the maintainer's in the
  files, the history, the release page or the release files. Commit metadata
  uses only the handle and GitHub noreply addresses. Seven commits of
  2026-11-30 carry `Claude-Session` links to private sessions; they stay,
  because their removal would rewrite the commit of the release tag.
- At the maintainer's word: the 15 merged `claude/` branches and their
  worktrees removed, then `claude/q59` too. The repository has only `develop`,
  `main` and `master`.
- The repository's About box: the website is the Pages address, 8 topics added
  (18 now), and the description says "Preview release 2.2.0 for Windows."
- `d5f7dea`: Q59 fixed. `wwizard.h` includes `config.h`.
- The maintainer chose the domain `openviacam.org` for the project page (not
  `.io`: about 11 against 50 US dollars a year). On 2026-12-02 both names were
  free (registry lookups). Not bought yet.

**Verified.**
- CI on `main` (`d220268`): Windows, Linux and Rust green.
- `gh attestation verify --source-ref refs/heads/main` accepts the installer and
  the `eviacam.exe` in the zip; with `refs/heads/main`, a build of `develop` is
  refused. The SHA-256 values that GitHub stores for the two files are the same
  as on the release page.
- The installer says version 2.2.0; GitHub's latest release is `v2.2.0`.
- By the maintainer: in the installed 2.2.0, **Check for updates** says "No
  updates available" (step 9).
- The project page answers HTTP 200; the links on the release page work.
- Q59 in Ubuntu 26.10 with `./configure --enable-updates-check`: before the
  fix, four errors in `wwizard.cpp`; after it, `wwizard.cpp` and
  `wwizardmanager.cpp` compile (`make -k`). The full build stops at the
  intended guard in `checkupdates.cpp` (wxWidgets 3.3 needed, Ubuntu has 3.2).
  CI on `d5f7dea`: Windows, Linux and Rust green.

**Not tested.** The Q45 cases (wrap, working area, gesture-click return) at
150%. The program on a Linux desktop.

### State

R1 is out: OpenViacam 2.2.0, tag `v2.2.0` on `d220268`, the latest release.
`main` = `f494ef9`; `develop` = the commit of this entry, on top of `d5f7dea`
(Q59), committed and pushed at close. Pages is live at
<https://lordblacksun.github.io/openviacam/>; the `github-pages` environment
accepts only `main`. The default branch is `main`. Only the branches `develop`,
`main` and `master` remain, with no extra worktrees. The domain
`openviacam.org` is chosen and not bought.

### Brief

OpenViacam 2.2.0, the first release, is out: T3 is complete, the downloads pass
the attestation and SHA-256 checks, and the installed program finds no newer
version. A bug pass by two agents found no fault in the program, an AI
transparency page and the project page are live, and no personal data is
public. Q59 is fixed on `develop`. Next: the maintainer buys `openviacam.org`,
then DNS and Pages, then SignPath and the Italian review.

### Next (open ends)

- The maintainer buys `openviacam.org` (Cloudflare Registrar recommended,
  Porkbun second; owner privacy on). Then: the TXT record that verifies the
  domain in GitHub, the A, AAAA and `www` records from GitHub's documentation of
  that day, the custom domain and HTTPS in Pages, and the links in the README,
  the release page and the project page.
- Apply to SignPath Foundation (`RELEASE-R1.md` step 10, `PLAN.md` R1 item 2).
- The Weblate project, and the Italian review of the drafts.
- An installer fix for Q60 (4), if wanted: remove the `Run` value when the
  start box is cleared.

slug: viacam
hash: d5f7dea
signed: Claude Opus 5.5 (closer, all of the session); Claude Opus 5.5 and Claude Sonnet 5.5 (two read-only review agents), each finding checked by the closer

## 2026-12-02T00:39:49+01:00 — the version 2.2.0, the project page, and the plan for T3 section 9

**Context.** The maintainer asked for the uninstall test, a release checklist, a
GitHub Pages site and the first release. He also asked two questions: does a
Pages site need rate limiting, and is a security review with another model
necessary before R1.

**Done.**
- Answers given. Pages: no rate limiting is necessary or possible. Pages sends
  only static files from GitHub's network; the page has no scripts, no forms
  and no outside files. A security review: not necessary for R1, because a
  review ran in the session before and R1 downloads nothing. Recommended
  before R2, which adds an installer download (D10, stage 2).
- `8d6b9a0`: the version is 2.2.0 in `vcpkg.json`, `CMakeLists.txt` and
  `configure.ac`, at the maintainer's word (D19). `RELEASE-R1.md` steps 2 and
  3 are done.
- `05d5bbb`: a project page for GitHub Pages (`site/index.html`,
  `site/style.css`) and its workflow (`.github/workflows/pages.yml`,
  `upload-pages-artifact` v5.0.0 and `deploy-pages` v5.0.1, looked up from
  their releases, pinned to commit hashes). The page has the maintainer's own
  text "Why this project exists", in simple English, with the credit to César
  Mauri Loba. Large text and a large download button for users of a head mouse.
  A Content-Security-Policy permits only the page's own stylesheet.
- Both commits went into `develop` by fast-forward, at the maintainer's word
  (the page commit was rebased onto the version commit; the one conflict in
  `CHANGES.md` kept both lines).
- Before the uninstall test, a record of what the installer put on the PC: the
  start entry (`HKCU\...\Run\OpenViacam`, switched on), the uninstall entry
  (per user, 2.1.4), the Start menu shortcut, the program folder under the
  user's local programs folder, and the settings key `HKCU\Software\eviacam`.
  After the uninstall, all must be gone except the settings key.

**Verified.**
- The three version numbers agree: the CI check, run locally, gave one value,
  2.2.0.
- CI on `05d5bbb`: Rust, Build (Linux) and Build (Windows x64) green.
- The page renders in Edge (headless screenshot, dark mode). Every repository
  file that it links to exists.

**Not tested.** The Pages workflow has not run: it runs only on `main`. The 2.2.0
build ran in front of no person.

### State

`develop` = the commit of this entry, on top of `05d5bbb`, committed and pushed
at close. The version is 2.2.0 (D19). T3: sections 1, 2, 3 and 8 pass;
section 9 waits for the maintainer's next normal start of the PC: OpenViacam
must start at sign-in (9.1); then he uninstalls it (9.2), and a registry check
against the record in this entry replaces the second sign-out (9.3). Then R1
follows `docs/fork/RELEASE-R1.md` steps 4 to 9. The project page is in
`site/`; it goes live after R1, when `main` is the default branch and Pages
uses "GitHub Actions" as its source. Ten merged work branches and their
worktrees remain (the eight of the session before, plus
`claude/version-2.2.0` and `claude/site`), all unlocked; removing them needs
the maintainer's word.

### Brief

The version is now 2.2.0, and a project page for GitHub Pages is ready, with
the maintainer's own words and the credit to the original author. CI is green
on both commits. Only T3 section 9 is left before R1: at the next start of the
PC, OpenViacam must start by itself; then the maintainer uninstalls it, and a
registry check confirms the result. Next: R1 steps 4 to 9, then the default
branch and the Pages setting.

### Next (open ends)

- T3 section 9 at the next start of the PC; then "check" against the record
  above.
- R1: `develop` into `main`, the installer, `gh attestation verify`, the
  SHA-256 values, the release `v2.2.0`, the update check in the program.
- After R1: `main` as the default branch, Pages source "GitHub Actions", the
  page address in the repository's About box.
- SignPath Foundation, the Weblate project, the Italian review.
- Removing the ten merged work branches and worktrees, at the maintainer's word.

slug: viacam
hash: 05d5bbb
signed: Claude Opus 5.5 (closer, all of the session)

## 2026-12-02T00:11:07+01:00 — the T3 test round, 14 fixes, the build attestation, the R1 page and the translations

**Context.** The maintainer ran the T3 checklist (`docs/fork/TEST-T3.md`) with a
webcam on Windows 11, one step at a time, with CI installers. The webcam is high
above the desk, but it saw the face, so the tests with the head worked. Each
fault found went into a fix, a new installer, and a test again.

**Done.**
- T3 found three faults, fixed at once: the installer did not contain `THANKS`,
  so the About box showed an error (Q29, `4a6a02c`); the update check said
  "Conection failed" for GitHub's 404 "no release yet", because wxWidgets 3.3
  sets the state "failed" for a status of 400 or more (Q31, `578b5fb`); the
  About box presented Enable Viacam, not OpenViacam (Q32). The maintainer chose
  the layout of VeraCrypt's About box: OpenViacam first, then "Based on Enable
  Viacam" with all the original credit (`62b83a9`).
- T3 also found three things for after R1, recorded: a slow camera picture
  while a dialog is open (Q30), a dwell click at start when pointer control is
  on at startup (Q33), and the docked click window over title bars (Q34).
- A security review at the maintainer's question found no path to remote code
  execution. From it: the advice to turn off UAC is removed from an original
  message (Q55), and each Windows build gets a GitHub build attestation
  (`actions/attest` v4.2.2, looked up from its source), with the SHA-256 of
  each file on the R1 page (Q56) (`c4cff92`).
- At the maintainer's word, with the cost stated and confirmed: one Fable
  agent made a list of 7 purposeful features (first: recovery when the camera
  or the tracker fails), and two Sonnet agents found and fixed 9 faults. The
  lead checked each fix against the code and the wxWidgets source before the
  commit: Q35 to Q39 in `src/` (`1fcf93b`), Q45 to Q48 in the support code
  and CI (`99c4479`).
- `85c845b`: the R1 steps and release page (`docs/fork/RELEASE-R1.md`), and
  the README, SECURITY.md, PLAN.md and TEST-T3.md made current, in STE.
- `ac3a2aa`: the wxWidgets translations of 15 languages for the standard
  buttons (Q57), and the nine new texts in the template and all 18 languages,
  as hidden machine drafts (fuzzy) for translators (Q58). The maintainer chose
  a Weblate project (Hosted Weblate, free Libre plan) over Transifex.

**Verified.**
- T3 by the maintainer, installer of `99c4479`: sections 1 (1.4 not done), 2,
  3 and 8 pass. Also passed: 4.3 (full calibration) and 5.1.
- CI on `99c4479`: Rust, Linux and Windows green; the new installer-folder
  check passed. `gh attestation verify` accepted the downloaded installer: built
  by `build-windows.yml` on `develop` from commit `99c4479`.
- The 15 wxWidgets files are identical to upstream v3.3.3 (blob hashes checked
  against GitHub). All 18 catalogs and the 15 wxWidgets catalogs compile with
  `msgfmt.py`; the drafts stay hidden; all nine new texts match the program's
  strings (Italian test with the fuzzy marks removed).
- CI on `ac3a2aa`: Rust, Linux and Windows green; the installer check printed
  "57 files checked, 218 help files, 15 wxWidgets translations".

**Not tested.** The Sonnet fixes Q35 to Q39 and Q45 to Q47 ran in front of no
person. Q45 needs a display scale of 125% or 150%; Q46 needs a Linux install.
T3 sections 4.1, 4.2, 5.2 and 5.3, 6, 7 and 9 are not done.

### State

`develop` = the commit of this entry, on top of `ac3a2aa`, committed and pushed
at close. T3: sections 1, 2, 3 and 8 pass; section 9 (uninstall) waits for the
maintainer's next restart; then R1 can be tagged. The R1 steps and page are in
`docs/fork/RELEASE-R1.md`; the version of R1 is not chosen yet (recommended
2.2.0, in three files before the tag). Every Windows build has a verified
GitHub build attestation. Questions Q29 to Q39, Q45 to Q48 and Q55 to Q58 are
recorded in `PLAN.md`. The Italian drafts of the nine new texts wait for the
maintainer's review; the other languages wait for translators on Weblate. The
merged work branches `claude/thanks-file`, `claude/t3-fixes`,
`claude/about-box`, `claude/release-trust`, `claude/bugs-src`,
`claude/bugs-support`, `claude/docs-r1` and `claude/translations` and their
worktrees remain; removing them needs the maintainer's word.

### Brief

The maintainer's T3 test passed sections 1, 2, 3 and 8; only section 9
(uninstall) is left before R1, at the next restart. Tonight 14 faults were
fixed, each Windows build now has a verified GitHub build attestation, the R1
release page is drafted, and the standard buttons and new texts are ready for
translation. Next: the Weblate project (Hosted Weblate, Libre plan), the
Italian review, section 9, the R1 version (2.2.0 recommended), then the tag.

### Next (open ends)

- The Weblate project: account, project, the Libre plan request, the component
  (`po/*.po`, template `po/eviacam.pot`, branch `develop`), pull requests back.
- The maintainer reviews the Italian drafts (`clic` or `click`).
- T3 section 9 at the next restart; the rest of section 5 if wanted.
- The version of R1, then the steps of `docs/fork/RELEASE-R1.md`.
- Removing the eight merged work branches and worktrees, at the maintainer's word.
- The feature list for Part B (recovery first), and Q30, Q33, Q34 after R1.

slug: viacam
hash: ac3a2aa
signed: Claude Opus 5.5 (closer, all of the session); Claude Fable 5.2 (feature list) and Claude Sonnet 5.5 (two subagents, Q35 to Q39 and Q45 to Q48), each checked by the closer

## 2026-12-01T01:05:09+01:00 — A6 and A8 landed after a power cut, the review before R1, and the T3 checklist

**Context.** A power cut stopped the session after the last entry. That session
had committed A6 (`87db3a2`) and A8 (`c93ed9c`) on their branches, and had
started a review before R1 by two agents (the release path, and the C++ changes
of A6 and D14). Nothing of it was logged. This session checked the damage,
landed the work, and finished the review at the maintainer's word.

**Done.**
- After the power cut: the system event log confirms the unexpected shut-down.
  The repository and its worktrees were checked: Git objects intact, no damaged
  tracked file. A6 and A8 went into `develop` by fast-forward.
- `b91c359`: three release findings fixed (gettext 0.21 for Ubuntu 24.04 LTS and
  Debian 12, D15; the start-at-sign-in value with `Root: HKA`; a licences folder
  in the installer and the zip).
- `59f15ec`: the rest of the review. The cameras now open by their raw position
  in the DirectShow list, in both camera drivers (one unreadable entry made each
  later camera open another camera); an ID that two cameras share is not used;
  the calibration state changes under a lock (Q9); the Windows CI checks that
  the three version numbers agree and that each `.po` file gives a language
  folder; the Linux CI allows Git to use the checkout (`safe.directory`).
- Rulings, all from the maintainer: D16 (Q23: R1 is a normal release with a
  numeric tag, such as `v2.2.0`, with "preview" in its title), D17 (Q21: no
  change until a user of a head mouse is asked; Q28: no change), D18 (Q24 to
  Q27: no change). No review question waits for a ruling now.
- `docs/fork/TEST-T3.md`: the T3 checklist for R1, nine sections, with the menu
  and button names read from the source. R1 needs sections 1, 2, 3, 8 and 9.

**Verified.**
- Windows: release build after the camera and lock fixes, 9 of 9 steps, exit 0,
  no warning. A test program (not committed) read the DirectShow list with the
  new code: two cameras, raw position equal to the list number, each with its
  own ID; it opened no camera.
- Linux: the CI steps in Docker pass on Ubuntu 26.10 (gettext 1.0) and Debian 12
  (gettext 0.21), with 18 of 18 translations and no tracked file changed.
- The new Windows CI checks ran locally: pass, a forced fail, 18 of 18.
- CI on GitHub: on `b91c359`, Linux failed only at the last `git status` check
  ("dubious ownership"). On `59f15ec`, `ec6f9f9` and `7bed360`, Rust, Linux and
  Windows are all green, so the `safe.directory` fix and the new checks work.
  The installer for T3 is the artifact `openviacam-windows-x64-setup` of the
  Windows run on `ec6f9f9`.

**Not tested.** No change ran in front of a person. Each is "built, not tested".
Also not tested: a camera list with an entry that cannot be read (no such device
here).

### State

`develop` = `4092542` (this entry) plus a last commit that makes this State
true, committed and pushed at close. CI on `7bed360`: Rust, Build (Linux) and
Build (Windows x64) green; the commits after it change documents only. Every
question from the reviews has a ruling (D14, D16, D17, D18). At the
maintainer's word, the merged work branches `claude/a6-cameras`,
`claude/a8-linux` and `claude/review-fixes` and their worktrees are removed.
Only `develop`, `main` and `master` are left as branches, and the main folder
has `develop` checked out.

### Brief

OpenViacam's code for release R1 is complete: the camera selection (A6), the
Linux build in CI (A8) and the fixes of a review before R1 are in `develop`,
and CI is green on Windows, Linux and Rust. Every review question has a ruling;
R1 will be a normal GitHub release with a numeric tag. Nothing is tested by a
person yet. Next: the maintainer runs the T3 checklist (`docs/fork/TEST-T3.md`)
with a webcam; if sections 1, 2, 3, 8 and 9 pass, tag and publish R1.

### Next (open ends)

- The maintainer's T3 test round with `docs/fork/TEST-T3.md`.
- Then R1: choose the version number, set it in the three files, tag, publish.
- Q21: ask a user of a head mouse during T4.

slug: viacam
hash: 4092542 (the closing correction of State is on top of it)
signed: Claude Opus 5.5 (closer; the session before the power cut was also Claude Opus 5.5)

## 2026-11-30T17:43:42+01:00 — the rulings on Q8 to Q22, and the clean-up

**Context.** The maintainer said to do two open ends of the last entry: the
rulings on Q8 to Q22 (he accepted each recommendation), and the clean-up of
branches, worktrees and the local build folder.

**Done.**
- Clean-up, at the maintainer's word: the merged branches `claude/q6-wrap` (also
  on GitHub), `claude/fix-program`, `claude/fix-vision`, `claude/tidy` and
  `claude/questions` and their three worktrees are removed. None had work that
  was not in `develop`. The local `origin/HEAD` now points to `develop`.
- The local build folder works again: `cmake --preset windows-x64-release
  --fresh`. vcpkg took OpenCV and wxWidgets from its cache. Nothing was deleted.
- D14: fixes in the C++ program for Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16,
  Q17 and Q22. Q20 changed in the Rust port only. Q22 also in the Rust port. No
  change for Q18 and Q19. Q21 stays open.
- Two findings were different when they were checked again (see D14): the Q8
  box is "Enable eViacam at startup", and for Q11 OpenCV 4.14.0 already empties
  the frame when a read fails (from its source, `VideoCapture::read`).
- Q10 needed Q16 first: with `exit(1)` removed, an exception would leave the
  tracker lock locked. The lock is now a scoped `wxCriticalSectionLocker`.

**Verified.**
- Full local release build of `develop` and of this branch: 73 of 73 steps,
  exit 0. The only compiler warning (`keyboardcode.cpp`, `_WIN32_WINNT`) is in
  both builds, so the fixes add no warning.
- Rust, test first: four new tests failed on the old code (two show the old
  drift rule, one the old 0% progress, one an `i64` overflow panic), then
  passed. `cargo test --workspace`: 82 passed (30 dwell, 20, 32). `cargo
  clippy --all-targets` and `cargo fmt --check` clean.

**Not tested.** No fix ran in front of a person. Each is "built, not tested".

### State

`develop` = `1acef25` (the D14 fixes and this entry) plus a last commit that
makes this State true, committed and pushed at close. CI on `1acef25`: Build
(Windows x64) and Rust green; its installer is the one for the T3 tests. The
work branch `claude/review-fixes` and its worktree are removed, at the
maintainer's word. Only `develop`, `main` and `master` are left as branches.
The local build folder works.

### Brief

OpenViacam has the maintainer's rulings on the code review: eleven more fixes
in the C++ program, among them a calibration that could not be cancelled and a
tracker error that closed the program with no message, and a better dwell rule
in the Rust port. The old branches are removed and the local build works again.
Nothing new is tested by a person yet. Next: the maintainer's T3 tests, Q21,
then A6, A8 and R1.

### Next (open ends)

- The maintainer's T3 tests of A2 to A7, Q6, Q7, the 12 earlier fixes and the
  fixes of D14. For D14: cancel a motion calibration with Esc; open the wizard
  two times; use the hotkeys, then close the program; read the last line of the
  About box.
- Q21: ask a user of a head mouse.

slug: viacam
hash: 1acef25 (the closing correction of State is on top of it)
signed: Claude Opus 5.5 (closer, D14 fixes, clean-up)

## 2026-11-30T13:45:35+01:00 — wrap fixes, a code review with 12 fixes, and the public pages

**Context.** The maintainer asked for the Q6 fix, then for Q7, then for a bug-fixing
review by two agents (Claude Sonnet 5.5) at a stated cost, and for a professional
repository. The lead checked each agent fix again before any commit.

**Done.**
- Q6 (`6219834`) and Q7 (`098868a`): the two "wrap pointer" bugs, fixed in the C++
  program and in the Rust port, test first (D12).
- Review A (`bf138ce`): six defects in `src/`, `wxutil/` and `simplelog/`. The most
  visible: the CPU usage "Low" was stored as "Lowest". Review B found the same bug
  on its own.
- Review B (`66c1f67`): five defects in the camera code and the tracker, and one in
  CI: the installer did not have the 18 translations.
- Public pages (`7ef9a7c`): a README with the real status, badges and the test
  build; `docs/fork/CREDITS.md`; a current `SECURITY.md`; D13.
- GitHub settings, at the maintainer's word: `develop` is the default branch (D13);
  ten topics; the empty wiki and Projects tab are off; private vulnerability
  reporting is on (it was off, but `SECURITY.md` sent people to it).
- The plan has Q8 to Q22: the review items that change behaviour or are not
  certain.

**Verified.**
- Q6 and Q7: the Rust tests failed before each fix and passed after it. CI on
  `098868a`: both workflows green, so the full C++ build has the wrap fixes.
- Each of the 12 fixes was read again by the lead in its context. Each changed C++
  file compiles with the release flags (`cl` exit 0), on the final `develop` too.
- On `7ef9a7c`: `cargo fmt --check` and `cargo clippy -D warnings` clean, `cargo
  test --workspace` 78 passed, no conflict markers, the commit messages are the
  approved ones.
- CI on `7ef9a7c`: Rust and Windows build green. The program download of that run
  has all 18 translation files (`<lang>/LC_MESSAGES/eviacam.mo`); before review
  B it had none. The installer grew from 10.2 MB to 10.3 MB. The installer itself
  was not opened.

**Not tested.** No fix of this session ran in front of a person. Each is "built,
not tested".

**A correction in the session.** When review B was rebased, one conflict marker
line (`|||||||`) stayed in `CHANGES.md`. It was found in the output, removed and
the commit amended before any push.

### State

`develop` = `7ef9a7c` plus this entry, pushed. It is the default branch. `main` is
`b2b297f`; `master` is upstream `a4032ed`. The work branches `claude/q6-wrap`
(also on GitHub), `claude/fix-program`, `claude/fix-vision` and `claude/tidy`, and
their three worktrees, are merged and still exist; removing them needs the
maintainer's word. The local build folder `out/build/windows-x64-release` still
points to the folder where the repository was before it moved, so a full local
build needs a new configure.

### Brief

OpenViacam fixed both "wrap pointer" bugs and 12 defects from a two-agent code
review, among them a CPU setting that was never kept and an installer without its
translations. The repository has current public pages, full credits, private
security reporting, and `develop` as its default branch until R1. Nothing new is
tested by a person yet. Next: the maintainer's T3 tests, his rulings on Q8 to Q22,
then A6, A8 and R1.

### Next (open ends)

- The maintainer's T3 tests of A2 to A7, and now of Q6, Q7 and the 12 fixes
  (for example: CPU usage "Low" stays "Low" after a restart; the installed program
  shows Italian or Spanish menus).
- Rulings on Q8 to Q22.
- Delete the merged work branches and worktrees: on the maintainer's word.
- A new configure of the local build folder.

slug: viacam
hash: the commit that adds this entry (on top of 7ef9a7c)
signed: Claude Opus 5.5 (closer, lead, Q6, Q7, public pages) · Claude Sonnet 5.5 (review A, review B)

## 2026-11-30T11:55:33+01:00 — the long plan, CI, steps A3 to A7, B0 and B1, and going public

**Context.** The maintainer asked for a long plan and as much work on it as one
session can do. He is not the end user, so the plan is built around tests that do
not need one. Three builder agents (Claude Sonnet 5.5) did A4, B0 and B1 in their
own worktrees, at the maintainer's word; the lead reviewed and re-ran their checks.

**Done.**
- `docs/fork/PLAN.md` is the long plan: four ways to test (T1 automatic, T2
  replay, T3 the maintainer's smoke test, T4 real users), steps A1 to A8 and B0 to
  B9 with "done when" tests, Gate P, release R1, Part B technology with versions
  looked up the same day, open questions and an estimate.
- D10: the maintainer chose a secure update method. The old plain-HTTP check was
  already compiled out (only Autotools could turn it on).
- A2 (`647dcd6`): Windows CI with vcpkg at the exact baseline, a binary cache, and
  actions pinned to commit hashes.
- A5 (`5e85677`): one sentence on the wizard's click page that says how the dwell
  click works. The original text is unchanged, so its translations stay correct.
- A3 (`60a781b`): the update check asks the GitHub Releases API over HTTPS, reads
  only a version number, and downloads nothing. It is off until the user says yes
  on the last wizard page, under a new settings key, so an old "yes" is not used.
  The links to the original website use HTTPS.
- B1 (`2807f99`): Rust crates for the One Euro filter with a tremor dead zone, the
  pointer feel and the dwell click; 77 unit tests. The ports keep odd C++
  behaviour on purpose, each marked `ODD:`. One is a real bug: with "wrap
  pointer" on, a move past the left or top edge goes three times too far
  (`wxutil/mousecontrol.cpp`; now plan question Q6).
- B0 (`2fde37a`): a test bench. Synthetic videos with known movement, and a replay
  of the original tracker, unchanged, with reference numbers (in the plan). The
  original tracker follows smooth movement well, but drifts by about 64 px after
  sudden jerks.
- Gate P: a scrub check of all 8 fork commits found no private content (three
  advisory notes). The maintainer made the repository public. The first CI runs
  had not started on the private repository (a billing limit); after the change
  they ran.
- A7 (`8795843`): an Inno Setup 7.1.1 installer, made by CI after a SHA-256 and
  signature check of Inno Setup itself. It installs per user by default.
- A4 (`38a76eb`): the 18 translations are compiled with CPython's `msgfmt.py`
  (v3.15.2, unchanged). vcpkg's gettext was dropped at the maintainer's word,
  because it took more than 90 minutes to build. A check makes the build fail if
  a `.mo` file is missing.

**Verified.**
- CI on `2fde37a`: Rust green on Windows and Ubuntu; Windows build green, with
  "eviacam.exe: x64, 11.3 MB, data files present." and the program as a download.
- CI on the A7 branch (`8795843`): green; "Inno Setup: SHA-256 agrees", and
  "OpenViacam-2.1.4-windows-x64-setup.exe: 10.2 MB".
- B1: `cargo fmt --check`, `cargo clippy ... -D warnings` and `cargo test
  --workspace` (77 passed) re-run by the lead with the same result.
- B0: `tools\bench\run-bench.ps1` re-run by the lead: the same table to four
  decimal places, and both runs of each scenario identical.
- A3: a byte search of `eviacam.exe` finds the HTTPS addresses and no plain-HTTP
  address of the original server.
- A4: the missing-file check fired on a planted fault (the Italian `.mo` replaced
  by a folder: exit 1), and passed after clean-up (exit 0, 18 files). The copied
  `msgfmt.py` has the same git blob hash as CPython's.
- Each rebase of the integration was built before `develop` moved.

**Not tested.** Nothing of A2 to A7 has run in front of a person. Each needs the
maintainer's T3 test (see the plan).

### State

Public repository `LordBlacksun/openviacam`, GPL-3.0-or-later. `develop` holds A1
to A5, A7, B0, B1, D11 and this entry; it was pushed at close. `main` is
`b2b297f`; `master` is upstream `a4032ed`. At the maintainer's word, all work
branches and worktrees of this session were removed after their work was in
`develop`, and so were the remote branches `claude/a1-cmake` and
`claude/a7-installer`. The repository now has only the branches `develop`, `main`
and `master`, and one worktree.

**After the entry (2026-11-30, 12:06 to 12:15).** D11 (how the software reaches
users: Inno for Part A, `winget` at R2, Velopack for Part B, the Microsoft Store
only after a test at the UAC prompt) was committed as `b1023ba` and pushed. CI on
`b1023ba`: Rust green on Windows and Ubuntu. The merged branches and worktrees
were removed (each was checked first: no uncommitted work, fully merged).

**Correction (2026-11-30, 12:40).** The Windows CI cache never worked. The cache
path had "..", which `actions/cache` does not accept; it only printed a warning
and the step was green, so every run compiled OpenCV and wxWidgets again. Found in
the log of the save step. The path is now absolute with no "..". The earlier
statement that the cache "is saved also when a later step fails" was true of the
design, not of the result.

### Brief

OpenViacam is public, with CI green on Windows for the C++ program and on
Windows and Linux for the new Rust crates. The program now has a secure,
opt-in update check, compiled translations, a clearer click page and a Windows
installer made by CI, all built but not yet tested by a person. A test bench
measures the original tracker with numbers, and it drifts after sudden jerks.
Next: the maintainer's smoke tests of A2 to A7, then A6, A8 and the first
preview release.

### Next (open ends)

- The maintainer's T3 tests: the CI download on a clean PC (A2), the update check
  (A3), the program in Italian or Spanish (A4), the click page (A5), install and
  uninstall without administrator rights (A7).
- Q6: fix the wrap pointer bug in Part A? (Recommendation: yes.)
- The wxWidgets catalog for standard buttons (A4 follow-up).
- A6 (camera list), A8 (Linux build in CI), release R1, then SignPath signing.
- More face images for the bench, and recorded videos of real movement.
- D11: the Microsoft Store test (can a packaged head mouse use the pointer at a
  UAC prompt?) before any Store release.

slug: viacam
hash: the commits that add and complete this entry (2df93dd, and the commit on top of b1023ba)
signed: Claude Opus 5.5 (closer, lead, A2, A3, A5, A7, D11) · Claude Sonnet 5.5 (A4, B0, B1)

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
