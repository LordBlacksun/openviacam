# The wxWidgets translations

These files are copies of the translations of wxWidgets itself: the standard
buttons and dialogs (for example "OK", "Cancel", "Yes", "No"). The Windows
build compiles each one to `<lang>/LC_MESSAGES/wxstd.mo`, next to the program.
The Linux build does not use them, because Linux has them in the wxWidgets
package of the system.

| Item | Value |
|---|---|
| Source | The folder `locale/` of the wxWidgets 3.3.3 source, as vcpkg builds it (the version in `docs/fork/CREDITS.md`) |
| Upstream | https://github.com/wxWidgets/wxWidgets/tree/v3.3.3/locale |
| Licence | wxWindows Library Licence (GPL-compatible) |
| Copy made | 2026-12-01 |
| Changes | None, except one name: upstream `gl_ES.po` is `gl.po` here, to agree with `po/gl.po`. |

Languages: the 15 languages of `po/` that wxWidgets has. wxWidgets has no
translation for Asturian (`ast`), Hebrew (`he`) or Occitan (`oc`), so those
show the standard buttons in English.

When wxWidgets changes version, copy the files again from the new version, and
update this table.

To check a copy, compare it with the upstream file of the same tag.

| File | Git blob SHA-1 |
|---|---|
| `ar.po` | `3015b132fc8dd44a2fd7b518982575f83793d7e6` |
| `ca.po` | `17a9d77ddd1a9f77809a03d92c26c6923aba61eb` |
| `de.po` | `eddc7e003e4605d48f9f0b9148a5e6b939fab8d1` |
| `el.po` | `dbaa7ffaf8a0839821c6ad7ceb506f047d6bcff3` |
| `es.po` | `5e85eeb67ef61628db5626edc4e1fc34f9533e44` |
| `fr.po` | `f042987be8e424383d1cea58997eac1c3bc159c3` |
| `gl.po` | `9537e0fae1cf5c1ec776154a70a5b15be479778d` |
| `it.po` | `cf05eb24e86dfd06f312ebbb3b82ac94228fd4cf` |
| `ja.po` | `7ec0a69fc63361d63e537437cece4e3b93ebc5bd` |
| `lt.po` | `1592273c430985a8cd2b320083d569e8c1b846dd` |
| `pt_BR.po` | `fd74e1d15ca4c20e1c902da91711e5f751e64a75` |
| `ru.po` | `03217abed8de79aada7365eff09c71f12713905d` |
| `tr.po` | `16125950d1cb8194c5f31704c3fdaeeed7c0aa54` |
| `zh_CN.po` | `59530f7febc9279b46fa2484a59fc55c7f42dfb2` |
| `zh_TW.po` | `4d2eb6d77e0e05848214222cc6312344e2524cc0` |
