# OpenViacam: credits

OpenViacam exists because of the work of many people. This file names them, and
it lists the software that OpenViacam uses, with its licence.

## Enable Viacam, the original program

- **Cesar Mauri Loba** (CREA Software Systems) wrote Enable Viacam from 2008. He
  is the author of most of the code in this repository. See [AUTHORS](../../AUTHORS).
- **Contributors and translators** of the original project are named in
  [THANKS](../../THANKS). The translations in `po/` are their work.
- The users and staff of the **Associació Provincial de Paràlisi Cerebral (APPC)
  of Tarragona** tested the original program.
- The original work had the support of the **Generalitat de Catalunya**
  (Secretaria de Telecomunicacions i Societat de la Informació) and of the
  **Consorcio Fernando de los Ríos** (Junta de Andalucía). See the original
  [README](../../README) and [AGRAIMENTS.txt](../../AGRAIMENTS.txt).
- The original README says that Enable Viacam is "based on the award winning
  Facial Mouse software". In 2012 Enable Viacam got a second prize in the VI
  Premio Vodafone a la Innovación en Telecomunicaciones.

The full history of the original project is in this repository, on the branch
`master`.

## OpenViacam, the fork

- **Maintainer:** [LordBlacksun](https://github.com/LordBlacksun). He directs the
  work and makes each decision (see [DECISIONS.md](DECISIONS.md)).
- **AI assistants** (Claude, by Anthropic) write much of the new code and the
  documents, under the maintainer's direction. Each such commit names the
  assistant in a `Co-Authored-By` line, so the history shows who wrote what.
- **Contributors:** each person who sends a change is named in the git history.
- **The logo** (`.github/logo/`, `site/logo.svg`, `site/favicon.svg`) was
  drawn in 2026 for OpenViacam, after the logo of Enable Viacam by Cesar Mauri:
  the lens ring, the red of the original "e" (here a "V") and the pointer
  come from it. It has the licence of the project (GPL-3.0-or-later).

## Software and data that OpenViacam uses

| Item | Used for | Licence | Where |
|---|---|---|---|
| [OpenCV](https://opencv.org) 4.14.0 | Image processing and the face tracker | Apache-2.0 | Built by vcpkg (D7) |
| OpenCV face detector data (`haarcascade_frontalface_default.xml`) | Finds the face | Intel License Agreement (BSD style), Copyright (C) 2000 Intel Corporation | `src/data/` (the licence text is in the file) |
| [wxWidgets](https://www.wxwidgets.org) 3.3.3 | The user interface | wxWindows Library Licence | Built by vcpkg (D7) |
| videoInput, by Theodore Watson | Camera input on Windows (DirectShow) | MIT-style (the text is in the file) | `creavision/videoInput.*` |
| libwebcam, by Logitech | Camera controls on Linux | LGPL-3.0-or-later | `creavision/libwebcam/` (Linux build only) |
| The translations of wxWidgets 3.3.3 (15 languages), by the wxWidgets translators | The standard buttons and dialogs in other languages | wxWindows Library Licence | `po/wxstd/` (see `SOURCE.md` there) |
| `msgfmt.py`, from CPython v3.15.2 (written by Martin v. Löwis) | Compiles the translations | PSF License Version 2 | `tools/i18n/` (see `SOURCE.md` there) |
| NASA portrait of astronaut Chris Cassidy (photographer Josh Valcarcel) | Test input for the bench only. It is not in the program. | Public domain (United States government work) | `tools/bench/data/` (see `SOURCE.md` there) |
| [Inno Setup](https://jrsoftware.org/isinfo.php) 7.1.1 | Makes the Windows installer | Inno Setup License | Downloaded by CI. Not in this repository. |
| [vcpkg](https://vcpkg.io) | Builds OpenCV and wxWidgets | MIT | Build tool. Not in this repository. |
| Ubuntu Sans, by Canonical | The letters of the logo word "OpenViacam" (converted to shapes in the SVG and PNG files) | Ubuntu Font Licence 1.0 | `.github/logo/` (no font file is in this repository) |

The Rust crates in `rust/` use no outside crates.

If we forgot a person or a project, please open an issue. We will add them.
