# Security

OpenViacam controls the mouse for its user, and it uses the webcam. A fault in it can
take away the user's only way to use the computer. We take security reports
seriously.

## How to report

Use GitHub's private vulnerability reporting: open the **Security** tab of this
repository and select **Report a vulnerability**. Do not open a public issue.
(This feature is available when the repository is public.)

## What we know now

- The original program checks for updates over plain HTTP at each start. The plan
  removes this check or moves it to HTTPS (step A3 in
  [docs/fork/PLAN.md](../docs/fork/PLAN.md)).
- OpenViacam processes the camera image on the computer only. It does not send images
  anywhere. A change that sends camera data off the computer will not be accepted.
