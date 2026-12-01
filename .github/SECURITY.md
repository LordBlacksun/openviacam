# Security

OpenViacam controls the mouse for its user, and it uses the webcam. A fault in it can
take away the user's only way to use the computer. We take security reports
seriously.

## How to report

Use GitHub's private vulnerability reporting: open the **Security** tab of this
repository and select **Report a vulnerability**. Do not open a public issue.

## Supported versions

OpenViacam has no release yet. Security fixes go into the branch `develop`. The
original eViacam 2.1.4 gets no fixes from this project.

## What we know now

- The original program checked for updates over plain HTTP at each start. OpenViacam
  removed that check. The new check (step A3, decision D10) uses HTTPS to the
  GitHub Releases API only, reads only a version number, and downloads nothing. It
  is off until the user says yes.
- The Windows installer is not signed yet. Windows shows a warning when you start
  it. Code signing is planned for release R2 (see
  [docs/fork/PLAN.md](../docs/fork/PLAN.md)).
- Until then, you can check a download in two ways. Each release page gives the
  SHA-256 of each file. And each Windows build has a GitHub build attestation,
  which proves that GitHub Actions built the file from this repository:
  `gh attestation verify <file> -R LordBlacksun/openviacam`.
- Download OpenViacam only from this repository. Other sites can give a changed
  copy.
- An original error message told users to turn off User Account Control (UAC).
  OpenViacam removed that advice. Do not turn off UAC for OpenViacam.
- OpenViacam processes the camera image on the computer only. It does not send images
  anywhere. A change that sends camera data off the computer will not be accepted.
