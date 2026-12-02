# Release R1: steps and release page

This file has two parts:

1. **The steps** to publish R1. The maintainer gives the word for each step.
2. **The release page**: the text for GitHub Releases. Copy it from the line
   "Copy from here" to the end of the file.

R1 is a preview. It is a normal release, not marked "pre-release", with a tag of
digits and dots only (D16).

## 1. The steps

Do them in this order.

1. **T3 is complete.** Sections 1, 2, 3, 8 and 9 of `TEST-T3.md` pass. Write the
   results in its table.
2. **Choose the version number.** Done: **2.2.0** (D19). The tag of R1 must be
   higher than the original (2.1.4), and the program must have the same number
   as the tag. If not, the update check of R1 tells each user that R1 itself is
   a newer version.
3. **Change the version** in three files, in one commit: `vcpkg.json`
   (`version-string`), `CMakeLists.txt` (`project(... VERSION ...)`) and
   `configure.ac` (`AC_INIT`). CI checks that the three agree. Done on
   2026-12-02.
4. **Bring `develop` into `main`** (fast-forward), and push `main`. The CI runs
   on `main` make the installer, the program folder and the build attestation.
   All three runs (Windows, Linux, Rust) must be green.
5. **Download the two files** from the Windows run on `main`:
   `openviacam-windows-x64-setup` (the installer) and `openviacam-windows-x64`
   (the program in a folder). Make a zip file of the program folder, named
   `OpenViacam-<version>-windows-x64.zip`.
6. **Check the installer:**
   `gh attestation verify <installer> -R LordBlacksun/openviacam --source-ref refs/heads/main`
   must accept it. Without `--source-ref`, the command also accepts a build of
   another branch (Q60).
7. **Get the SHA-256** of the two files, for example in PowerShell:
   `Get-FileHash <file> -Algorithm SHA256`. Put the two values in the release
   page.
8. **Make the release** on GitHub: tag `v<version>` on the commit of `main` that
   CI built, title "OpenViacam <version> (preview)", the release page below, and
   the two files. Not "pre-release". Not "draft" when it is ready. Before you
   make the tag, make sure that `<version>` is the same as `version-string` in
   `vcpkg.json` of that commit. No CI check does this (Q60).
9. **Check the update check:** in the installed program, **Help > Check for
   updates** must say "No updates available".
10. **Apply to SignPath Foundation** for free code signing (`PLAN.md`, release
    step 2).

---

Copy from here.

# OpenViacam 2.2.0 (preview)

OpenViacam moves the mouse pointer when you move your head. It needs only a
standard webcam. To click, you keep the pointer still for a moment (dwell click).
It is for people who cannot use a normal mouse.

OpenViacam is a continuation of Enable Viacam (eViacam) by César Mauri Loba. It
is not made by the original author, and it is not an official eViacam release.

## This is a preview

This is the first release of OpenViacam. The maintainer tested it with a webcam
on Windows 11. Users of a head mouse have not tested it yet. If you use it every
day, keep your current solution until you know that this one works for you.

**Please tell us what works and what does not.** See "Report a problem" below.

## What is new

Compared with eViacam 2.1.4, the last original release (2019):

- It runs on 64-bit Windows, with current libraries. (Tested on Windows 11. Not
  tested yet on Windows 10.)
- A new installer. It installs for your user only, so it does not need
  administrator rights. It can start OpenViacam when you sign in to Windows.
- The first-run wizard says how to click: move the pointer onto the target, then
  keep your head still.
- A safe update check. It is off until you turn it on. It asks GitHub over a
  secure connection, reads only the version number, and downloads nothing.
- The translations (18 languages) are in the installer.
- Many fixes: for example the "wrap pointer" setting, the calibration windows,
  the hot keys, and the size of the screen when the display is scaled.

The full list of changes is in
[docs/fork/CHANGES.md](https://github.com/LordBlacksun/openviacam/blob/main/docs/fork/CHANGES.md).

## Install on Windows

1. If Enable Viacam 2.1.4 or older is on the computer, uninstall it first:
   **Settings > Apps > Installed apps > Enable Viacam > Uninstall**. The
   OpenViacam installer does not replace it. Your settings stay on the computer.
2. Download `OpenViacam-2.2.0-windows-x64-setup.exe` below.
3. Open it. Windows can show "Windows protected your PC", because the installer
   is not signed yet. Click **More info**, then **Run anyway**.
4. If you want OpenViacam to start when you sign in, select **"Start OpenViacam
   when a user signs in to Windows"**. This box is off by default.
5. At the end, OpenViacam starts. If the first-run wizard does not open, open
   **Configuration > Wizard...**.

To remove OpenViacam: **Settings > Apps > Installed apps > OpenViacam >
Uninstall**. Your settings stay on the computer, so a new install keeps them.

## Check your download

Download OpenViacam only from this page. Other sites can give a changed copy.

**The SHA-256** is a fingerprint of the file. If one byte of the file changes,
the fingerprint changes. In PowerShell:

```
Get-FileHash .\OpenViacam-2.2.0-windows-x64-setup.exe -Algorithm SHA256
```

The result must be the same as this value:

| File | SHA-256 |
|---|---|
| `OpenViacam-2.2.0-windows-x64-setup.exe` | `<fill in at release>` |
| `OpenViacam-2.2.0-windows-x64.zip` | `<fill in at release>` |

**The build attestation** proves that GitHub Actions built the installer from the
public source code of this repository. With the GitHub command-line program
(`gh`):

```
gh attestation verify OpenViacam-2.2.0-windows-x64-setup.exe -R LordBlacksun/openviacam --source-ref refs/heads/main
```

The part `--source-ref refs/heads/main` makes sure that the build came from the
release branch, and not from a test branch.

The zip file has no attestation of its own. Check it with its SHA-256 above. You
can also check the `eviacam.exe` in the zip with the same command, because CI
makes an attestation for it too.

## Known limits

- **The installer is not signed.** Windows shows a warning. Code signing is
  planned for the next release.
- **Some new texts are in English only**, in every language, until translators
  add them. The standard buttons (for example "OK" and "Cancel") are in English.
- **The help pages and some windows still say "Enable Viacam" or "eViacam".**
- **Windows blocks clicks into some windows**, for example a User Account
  Control prompt, and programs that run as administrator. This is a Windows
  protection. A program can click there only when it is signed and installed
  in a protected folder. A fix is planned after the signed release.
- **"Enable eViacam at startup" turns pointer control on at once.** Then a dwell
  click can occur before you are ready, where the pointer is when the program
  starts. Move your head after the start, or keep this setting off.
- **The click window at the top of the screen can cover the title bars** of
  other windows. To change this, open **Configuration > Options... > Profile
  options > Click** and select **Auto-hide**, or another **Location**.
- **To stop the start at sign-in, do not install again with the box cleared.**
  The installer does not remove the start that an earlier install added. Use
  **Settings > Apps > Startup** and turn OpenViacam off, or uninstall OpenViacam.
- **Only the main monitor is used.**
- **Display scaling:** the maintainer used OpenViacam with a display scale of
  150%. At a scale above 100%, these settings are not tested yet: "wrap
  pointer", the restricted working area, and the return of the pointer after a
  gesture click.
- **Not tested yet:** a second camera, and the program on Linux. (CI builds the Linux program, but this release has no Linux
  download.)

## Report a problem

Open an issue on this repository. Tell us your Windows version, your camera, and
what happened. You do not need technical words. A short video helps a lot.

Do not report a security problem in a public issue. See
[SECURITY.md](https://github.com/LordBlacksun/openviacam/blob/main/.github/SECURITY.md).

## How this release was made

AI assistants (Claude, by Anthropic) wrote the code and the documents of this
release, under the direction of the maintainer. He made each decision, approved
each commit, and tested the program with a webcam. Every commit names the AI
model. There is no AI in the program, and the camera picture stays on your
computer. The details are in
[AI-TRANSPARENCY.md](https://github.com/LordBlacksun/openviacam/blob/main/.github/AI-TRANSPARENCY.md).

## Credit

Enable Viacam is the work of César Mauri Loba (CREA Software Systems) and its
contributors and translators, with the support of the APPC of Tarragona. The
**Sponsor** button on this repository goes to the original author.

OpenViacam is free software under the GNU General Public License, version 3 or
later.
