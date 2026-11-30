# OpenViacam

**An open continuation of Enable Viacam (eViacam), the free webcam mouse.**

OpenViacam moves the mouse pointer when you move your head. It needs only a
standard webcam. To click, you keep the pointer still for a moment (dwell click),
or you use a head gesture. It is for people who cannot use a normal mouse.

OpenViacam is a fork. It is not made by the original author, and it is not an
official eViacam release.

> **Status: work in progress. Not ready for use.**
> This repository does not give a working build yet. If you need a head mouse
> today, use the last original release, eViacam 2.1.4, from
> <https://github.com/cmauri/eviacam>.

## Why this project exists

Cesar Mauri wrote Enable Viacam from 2008, with tests by the users of the
Associació Provincial de Paràlisi Cerebral (APPC) of Tarragona. Its last release
was in 2019, and the original project has had no activity since 2022. On current
systems it is hard to build, it has no 64-bit Windows build, and it does not work
on Wayland desktops on Linux.

People still depend on it. OpenViacam keeps it alive and makes it better, so that
it stays available to the people who need it.

## Plan

1. **Preserve.** Make the original C++ program build and install again on 64-bit
   Windows, with current libraries. Change as little logic as possible.
2. **Improve.** Write new software, in Rust, with a modern face tracker that does
   not drift, a filter for involuntary head movement, an absolute mode, and new
   click methods. The preserved program is the reference for its tests.
3. **Reach.** Linux on Wayland, then other platforms if there is demand.

The full plan is in [docs/fork/PLAN.md](../docs/fork/PLAN.md). The decisions and
their reasons are in [docs/fork/DECISIONS.md](../docs/fork/DECISIONS.md).

## Testers wanted

The most useful help is from people who use a head mouse every day, and from
their carers and therapists. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Branches

| Branch | What it holds |
|---|---|
| `develop` | Current work. Pull requests go here. |
| `main` | Releases. |
| `master` | The original eViacam code, unchanged. |

## Credit

- **Enable Viacam** is the work of **Cesar Mauri Loba** (CREA Software Systems) and
  its contributors. See [AUTHORS](../AUTHORS) and [THANKS](../THANKS).
- The full history of the original project is kept in this repository.
- The **Sponsor** button on this repository goes to the original author, not to
  this project.

## Licence

GNU General Public License, version 3 or (at your option) any later version. See
[COPYING](../COPYING). Changes from the original are listed in
[docs/fork/CHANGES.md](../docs/fork/CHANGES.md), as the GPL requires.
