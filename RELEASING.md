# Releasing Potato

This folder (`Potato-repo`) is the source project. The files for people to download are in the `release` folder beside it; they do not
belong in the repository itself.

1. Make an empty repository on GitHub and put the contents of `Potato-repo` in it.
2. On GitHub: Releases, "Draft a new release", tag `v5.0.10` (Potato finds updates by this tag and by the name `Potato-Setup.exe`).
3. Paste `RELEASE-NOTES.md` as the text.
4. Attach everything else in the `release` folder.

The licence (GPL-3.0) asks for the source code beside the program: always attach `Potato-5.0.10-source.zip` too, and keep `LICENSE`,
`NOTICE` and `CREDITS.md`.
