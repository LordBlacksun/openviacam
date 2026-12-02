# T3 checklist for release R1

The smoke test (T3 in `PLAN.md`) for the Windows program. The maintainer does it
with a real webcam. Each test says what to do, what you must see, and which step
or fix it closes. Write the result in the table at the end.

Do all tests with one installer. Write its version and the commit of its CI run.

## Before you start

- A webcam. For test 6, also a second camera. The OBS Virtual Camera can be the
  second camera.
- The installer: on GitHub, open **Actions**, then the newest green run of
  **Build (Windows x64)** on `develop`. Download the artifact
  `openviacam-windows-x64-setup` and unzip it. (You must be signed in to GitHub.)
- The installer is not signed yet. Windows can show "Windows protected your PC".
  Click **More info**, then **Run anyway**.

## 1. Install (A7, A2)

| No. | Do this | You must see |
|---|---|---|
| 1.1 | Run the setup file. Choose "Install for me only". | No administrator prompt. |
| 1.2 | On the tasks page, select "Start OpenViacam when a user signs in to Windows". This box is off by default, so you must click it. Finish the install. | The program starts at the end of the install. |
| 1.3 | Open the Start menu, click **All**, and go to the letter O. (The Start search can need some time to find a new program.) | An entry "OpenViacam". |
| 1.4 | If you have a PC with no build tools on it, do 1.1 to 1.3 there too. If not, write "not done". | The program starts there. No error about a missing DLL. |

## 2. First run and the click (A5, Q8, Q13)

| No. | Do this | You must see |
|---|---|---|
| 2.1 | Let the first-run wizard start. If it does not start (for example because the PC has settings from an earlier run), open **Configuration > Wizard...**. Go to the page about the click mode. It comes after the two calibration pages. | Below the original text: "How to click: move the pointer onto the target, then keep your head still...". |
| 2.2 | Do what the text says, on the button "Click here to test". | The click occurs. The pointer follows your head. |
| 2.3 | On the last page, look at the box "Check for new versions at startup...". | The box is off. |
| 2.4 | On the last page, select "Enable OpenViacam at startup". Click **Finish**. | The wizard closes. |
| 2.5 | Open **Configuration > Wizard...** again. Go to the last page. | "Enable OpenViacam at startup" is on (Q8). Before the fix, it always showed "off". |
| 2.6 | Click **Cancel**. Then open the wizard one more time and click **Cancel**. | The wizard closes each time. The program continues to work (Q13). |

## 3. Daily use and saved settings (A1, A7)

| No. | Do this | You must see |
|---|---|---|
| 3.1 | Move the pointer to a target with your head, and dwell-click it. Do it on three targets. | Each click occurs where the pointer stops. |
| 3.2 | In **Configuration > Options... > Profile options > Click**, change the dwell time. Close the window. **File > Exit**. Start the program again. | The new dwell time is still set. |

## 4. Calibration and Esc (Q9)

| No. | Do this | You must see |
|---|---|---|
| 4.1 | **Configuration > Options... > Profile options > Motion > Assisted calibration**. When the first calibration window opens, press **Esc**. | The calibration ends. No second window opens. The old settings stay. The program continues to work. |
| 4.2 | Start the assisted calibration again. Do the first part. When the second window (up and down) opens, press **Esc**. | The same as 4.1. |
| 4.3 | Start it again and do the full calibration. At the end, click **Ok**. | The new settings are used. The pointer moves. |

## 5. Hotkeys and exit (Q12)

| No. | Do this | You must see |
|---|---|---|
| 5.1 | **Configuration > Options... > Profile options > Hotkeys**. Turn on "Enable OpenViacam" (F11). Close the window. | |
| 5.2 | Press **F11** two times. | The pointer control goes off, then on again. |
| 5.3 | **File > Exit**. | The program closes with no error. |

## 6. Two cameras (A6, not needed for R1)

| No. | Do this | You must see |
|---|---|---|
| 6.1 | **Configuration > Options... > General options > Camera > Change**. | The message "You should restart the application to apply this change". |
| 6.2 | Start the program again. | A list "Choose the camera to use", with both cameras. |
| 6.3 | Select the second camera. | Its image. |
| 6.4 | **File > Exit**, and start the program again. | The second camera, with no list. |
| 6.5 | Do 6.1 to 6.4 again, and select the webcam. | The webcam, also after the restart. |

## 7. Language (A4)

| No. | Do this | You must see |
|---|---|---|
| 7.1 | **General options > Language**: select Spanish (Español). Start the program again. | The menus are in Spanish. (The standard buttons, such as "OK", stay in English. This is known.) |
| 7.2 | Set the language back, and start the program again. | The menus are in your language. |

## 8. Update check and About box (A3, Q14)

| No. | Do this | You must see |
|---|---|---|
| 8.1 | **General options**: look at "Automatically check for updates at startup". | The box is off. |
| 8.2 | **Help > Check for updates**. | "No updates available". (There is no release yet.) |
| 8.3 | **Help > About...**. Scroll to the end. | At the top: OpenViacam, its version and a link to GitHub. Below: "Based on Enable Viacam". No error about `THANKS`. The last line of the thanks: "... and many other! Thanks all!" (Q14, Q29, Q32). |

## 9. Uninstall (A7)

| No. | Do this | You must see |
|---|---|---|
| 9.1 | Sign out of Windows and sign in again. | OpenViacam starts (the task from 1.2). |
| 9.2 | **Settings > Apps > Installed apps**: uninstall OpenViacam. | The program and its Start menu entry are gone. |
| 9.3 | Sign out and sign in again. | OpenViacam does not start. |

## Results

Installer version: 2.1.4  CI commit: `99c4479`  Date: 2026-12-01 (section 9: 2026-12-02)  Windows version: Windows 11 Home

| Section | Pass / Fail / Not done | Notes |
|---|---|---|
| 1. Install | Pass | 1.4 not done (no second PC). |
| 2. First run and the click | Pass | |
| 3. Daily use and saved settings | Pass | Once the Options window opened at start: a dwell click before the user was ready (Q33). |
| 4. Calibration and Esc | Not done | 4.3 (full calibration) passed. 4.1 and 4.2 not done. |
| 5. Hotkeys and exit | Not done | 5.1 passed. |
| 6. Two cameras | Not done | |
| 7. Language | Not done | |
| 8. Update check and About box | Pass | After the fixes Q29 (THANKS), Q31 (update check) and Q32 (About box). |
| 9. Uninstall | Pass | 9.1 passed: OpenViacam started when the PC started. 9.2 passed: the uninstaller (the command that Settings runs) removed the program, the shortcuts, the uninstall key and the `Run` value (registry and folder check). 9.3 was not done as a sign-in. A check of all sign-in start places (`Run`, `RunOnce`, Startup folder, scheduled tasks) found no OpenViacam entry. |

R1 needs sections 1, 2, 3, 8 and 9 to pass (steps A2, A3, A5, A7). A failure
in any section goes to `PLAN.md` before R1.
