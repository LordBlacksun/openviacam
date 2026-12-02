# Contributing to OpenViacam

Thank you for your help. OpenViacam is for people who cannot use a normal mouse.
Every decision starts from what those users need.

## The most useful help

1. **Test it, if you use a head mouse.** Tell us what works and what does not:
   your camera, your system, how you move, and how you click. You do not need
   technical words.
2. **Report problems.** Use the issue forms. A short video or a log helps a lot.
3. **Help with setup.** Carers and therapists often install the software. If a
   step is hard for you, that is a fault, and we want to know.
4. **Translate.** The original program has translations in 18 languages in `po/`.
   OpenViacam added a few new texts. Each has a machine draft, marked "fuzzy",
   which the program does not show until a person who speaks the language checks
   it. A Weblate page for translators is planned, so that you can translate in
   your browser. Until then, open an issue, or a pull request on `po/<language>.po`.
   Do not change `po/wxstd/`: those are the translations of wxWidgets itself.
5. **Code.** See below.

## Code

- The branch `develop` is the integration branch. Make a branch from `develop` and
  open a pull request back to `develop`. The default branch on GitHub is `main`
  (releases only), so select `develop` as the base of your pull request.
- Add a line to `docs/fork/CHANGES.md` for each change to the original code. The
  GPL requires this list.
- The branch `main` holds releases only. `develop` goes into `main` at a release.
- The branch `master` is the original eViacam code. Never change it.
- Keep a pull request small and about one subject.
- Say in the pull request how you tested the change. If you did not test it on a
  real camera, say so.
- Do not change the behaviour of the pointer or the clicks without a reason that
  comes from a user. Users learn the feel of the pointer, and a change can make the
  software harder to use for them.

## Licence of contributions

OpenViacam is licensed under GPL-3.0-or-later. When you send a contribution, you agree
that it is licensed under the same terms. Keep all existing copyright lines. If you
change a file, you may add your own copyright line.

## Conduct

Be kind and patient. Many people here have a disability, and some use slow input
methods. A short reply can take a long time to type. Give people time, and do not
make fun of anyone.

## Security

Do not report a security problem in a public issue. See [SECURITY.md](SECURITY.md).
