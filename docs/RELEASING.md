# Releasing and signing

For whoever publishes Stickybase. At the moment that is [Ammar](https://github.com/aymarri).

## Making a release

**Prepare it on a branch**

1. Set the version in `src-tauri/Cargo.toml`. Every other place reads it from there. Run `cargo check` in `src-tauri` to update `Cargo.lock`.
2. Write what changed in `docs/releases/<version>.md`, as plain text with one line for each point. People see it inside the app, and formatting would show up as symbols. The app adds the changes of other versions that someone skipped. Apps from before 1.4.5 can't, so 1.4.5 repeats those of 1.4.0 below a line that starts with "New in". The app leaves out everything below such a line.
3. Update the README, the user guide, Help and the [plan](DESIGN.md), including the version at its top. If a note or window looks different, `scripts/screenshots.cjs` makes the pictures again.
4. Open the [Build page](https://github.com/aymarri/stickybase/actions/workflows/build.yml), click **Run workflow** and choose the branch. This runs every check on real Windows desktops and takes 15 to 25 minutes. It releases nothing, except on the branch `phone`, which makes a draft like `main` does. Version 1.4.0 was made there.
5. Try the [test build](#test-builds) yourself.

**Release it**

1. Merge to `main`. On the Build page, click **Run workflow** again and choose `main`. If there is already a draft for this version, delete it first.
2. When every check has passed, a draft appears on the [releases page](https://github.com/aymarri/stickybase/releases). It should have four files: the Windows installer, the Mac beta, `SHA256SUMS.txt` and `latest.json`.
3. Read it and click **Publish release**. GitHub makes the version tag at that moment.
4. On a computer with the version before it, choose **Check for updates** and install it.

Nobody is offered the update before you publish.

`docs/releases/install.md` is added below the notes on GitHub. Its paragraph about version 0.1.0 can go when hardly anyone has that version any more.

### Test builds

Every push makes an installer. Open that build on the Build page and download **Stickybase-Windows** at the bottom. About Stickybase then shows the version with "test build" behind it.

Quit Stickybase and copy `notes.json` before you install one, because it uses the same notes. A test build already has the new version number, so it is not offered the finished release. Install that by hand over it.

### If a release is broken

Delete the release or mark it as a pre-release, and nobody else is offered it. The app then finds the one before it. People who already installed the broken one need a new release with a higher number, because the app never goes back to a lower one.

## The update key

The app installs an update only if it was signed with the private update key. The public half is in `src-tauri/tauri.conf.json`. The private half is in two GitHub secrets, and only the step that signs the release can read them:

- `TAURI_SIGNING_PRIVATE_KEY`
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`

Keep a backup of the private key and its password outside GitHub, because GitHub never shows a secret again. If the key is lost, installed copies refuse every later update and people have to install by hand. If someone else gets it, make a new key and tell people to install the next version by hand.

The release stops if the private key does not fit the public one in the app.

## The Windows warning

Windows warns about the installer because it has no Windows signature. The update key doesn't change that. No free option removes the warning straight away, and a paid certificate doesn't either, because Windows also looks at how many people have used a file.

[SignPath Foundation](https://signpath.org/) signs open source apps for free, with its own name as the publisher. It decides which projects to accept. Read its [current terms](https://signpath.org/terms.html) before applying, because they change.

| It asks for | Stickybase |
|---|---|
| An open source licence, with no closed parts | AGPL-3.0-only |
| Builds that come from the public code | GitHub Actions builds every release |
| A release that people can already download | Since version 0.1.0 |
| Two-step sign-in for everyone who can change the code | Check this in your GitHub settings |
| Some public reputation | Not yet. Apply when there are regular users, stars or reviews to point to. |

If it accepts, the release job has to sign the installer for Windows before it signs it for the updater. The other order would break the update signature.

The Microsoft Store is the other free route. It signs apps itself, but it needs a different kind of package, and the app's own updater would have to be turned off in it.
