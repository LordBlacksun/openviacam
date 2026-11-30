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
