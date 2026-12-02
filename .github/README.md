<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/openviacam-dark.svg">
    <img alt="OpenViacam" src="logo/openviacam-light.svg" width="440">
  </picture>
</h1>

**Move the mouse pointer with your head. You need only a standard webcam.**

[![Build (Windows x64)](https://github.com/LordBlacksun/openviacam/actions/workflows/build-windows.yml/badge.svg?branch=main)](https://github.com/LordBlacksun/openviacam/actions/workflows/build-windows.yml)
[![Build (Linux)](https://github.com/LordBlacksun/openviacam/actions/workflows/build-linux.yml/badge.svg?branch=main)](https://github.com/LordBlacksun/openviacam/actions/workflows/build-linux.yml)
[![Rust](https://github.com/LordBlacksun/openviacam/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/LordBlacksun/openviacam/actions/workflows/rust.yml)
[![Licence: GPL-3.0-or-later](https://img.shields.io/badge/licence-GPL--3.0--or--later-blue.svg)](../COPYING)

OpenViacam is a free head mouse for people who cannot use a normal mouse. When
you move your head, the pointer moves. To click, you keep the pointer still for
a moment (a dwell click), or you use a head gesture. It works with the webcam
that you have, and it is in 18 languages.

OpenViacam is an open continuation of Enable Viacam (eViacam), by Cesar Mauri.
It is not made by the original author, and it is not an official eViacam
release.

**Website:** [openviacam.org](https://openviacam.org)

## Download

**[Download OpenViacam for Windows](https://github.com/LordBlacksun/openviacam/releases/latest)**
(64-bit Windows; the installer, or the program in a zip file). It is free, with
no account and no advertising. The release page tells you how to install it and
how to check the download.

> **If you rely on a head mouse every day,** try OpenViacam beside your current
> solution first, and keep your current one until you know that OpenViacam works
> for you. Then tell us how it went: this helps more than anything else.

Download OpenViacam only from the
[GitHub release page](https://github.com/LordBlacksun/openviacam/releases). Other
sites can give a changed copy.

## What works

The maintainer tests each release with a webcam on Windows 11, with the
checklist [TEST-T3.md](../docs/fork/TEST-T3.md):

- The installer: it installs for your user only, with no administrator rights,
  it can start OpenViacam when you sign in, and the uninstall removes it.
- The first-run wizard, with a clear page about the dwell click.
- The pointer and the dwell click with a webcam, the assisted calibration, and
  saved settings.
- The update check: off until you turn it on, over HTTPS, and it downloads
  nothing.
- The About box: it shows OpenViacam first, and the original Enable Viacam with
  all its credit below.

What is not done yet:

- The installer is not signed, so Windows shows a warning. Code signing is
  planned.
- Some parts are built but not tested yet: two cameras, other languages, the hot
  keys, and, at a display scale above 100%, the "wrap pointer" setting and the
  restricted working area.
- **Linux:** you can build the program from the source code. It starts on
  current Ubuntu, but nobody has tested it with a webcam on a Linux desktop yet.
  It can move the pointer only on X11 desktops. Support for Wayland desktops
  (GNOME, KDE and others) is planned. See the Linux path in
  [docs/fork/PLAN.md](../docs/fork/PLAN.md).

## How you can help

- **Tell us what works, and what does not.** Most of all if you use a head mouse
  every day, or if you are a carer or a therapist.
  [Open an issue](https://github.com/LordBlacksun/openviacam/issues). You do not
  need technical words. A short video helps a lot.
- **Translate.** Some new texts are in English only.
- **Contribute** code, tests or documentation. See
  [CONTRIBUTING.md](CONTRIBUTING.md).

## Why this project exists

Cesar Mauri wrote Enable Viacam from 2008, with tests by the users of the
Associació Provincial de Paràlisi Cerebral (APPC) of Tarragona. Its last release
was in 2019, and the original project has had no activity since 2022. On current
systems it was hard to build, it had no 64-bit Windows build, and it does not
work on Wayland desktops on Linux.

People still depend on it. OpenViacam keeps it alive and makes it better, so that
it stays available to the people who need it.

## Plan

1. **Preserve (Part A).** Make the original C++ program build and install again
   on 64-bit Windows, with current libraries. Change as little logic as possible.
2. **Improve (Part B).** Write new software in Rust, with a modern face tracker
   that does not drift, a filter for involuntary head movement, an absolute mode,
   and new click methods. The preserved program is the reference for its tests.
3. **Reach.** Linux on Wayland, then other platforms if there is demand.

The full plan is in [docs/fork/PLAN.md](../docs/fork/PLAN.md). The decisions and
their reasons are in [docs/fork/DECISIONS.md](../docs/fork/DECISIONS.md). Each
change to the original code is in [docs/fork/CHANGES.md](../docs/fork/CHANGES.md).

## For developers

### Try the development build (Windows x64)

Only if you want to help test changes after the latest release. This build is
not for daily use.

1. Open the [Build (Windows x64)](https://github.com/LordBlacksun/openviacam/actions/workflows/build-windows.yml)
   page and select the most recent green run on `develop`.
2. Under **Artifacts**, download `openviacam-windows-x64-setup` (the installer)
   or `openviacam-windows-x64` (the program in a folder). You must sign in to
   GitHub to download. GitHub keeps each build for 14 days.
3. Optional: check that GitHub Actions built the file from this repository:
   `gh attestation verify <file> -R LordBlacksun/openviacam --source-ref refs/heads/develop`.
4. Tell us what happened. See [CONTRIBUTING.md](CONTRIBUTING.md).

### Branches

| Branch | What it holds |
|---|---|
| `main` | Releases. This is the default branch. The latest release is here. |
| `develop` | Current work. Pull requests go here, not to `main`. |
| `master` | The original eViacam code, unchanged. |

## Credit

- **Enable Viacam** is the work of **Cesar Mauri Loba** (CREA Software Systems)
  and its contributors and translators. See [AUTHORS](../AUTHORS) and
  [THANKS](../THANKS). The full history of the original project is kept in this
  repository.
- The original work had the support of the APPC of Tarragona, the Generalitat de
  Catalunya and the Consorcio Fernando de los Ríos (Junta de Andalucía).
- **OpenViacam** is maintained by [LordBlacksun](https://github.com/LordBlacksun).
  AI assistants write much of the new code under his direction. Each such commit
  names the assistant in a `Co-Authored-By` line. How AI is used, and what it
  does not do: [AI-TRANSPARENCY.md](AI-TRANSPARENCY.md).
- OpenViacam uses OpenCV, wxWidgets and other free software. The full list, with
  licences, is in [docs/fork/CREDITS.md](../docs/fork/CREDITS.md).
- The **Sponsor** button on this repository goes to the original author, not to
  this project.

## Licence

GNU General Public License, version 3 or (at your option) any later version. See
[COPYING](../COPYING). Changes from the original are listed in
[docs/fork/CHANGES.md](../docs/fork/CHANGES.md), as the GPL requires.

## Privacy

The website [openviacam.org](https://openviacam.org) has no cookies, no
analytics and no trackers. The program sends nothing, except the update check,
which runs only when you turn it on or select **Help > Check for updates**.

## Security

Do not report a security problem in a public issue. See [SECURITY.md](SECURITY.md).
