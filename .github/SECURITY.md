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
- OpenViacam processes the camera image on the computer only. It does not send images
  anywhere. A change that sends camera data off the computer will not be accepted.
