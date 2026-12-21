# Shortcut Trainer

A Mac app for learning keyboard shortcuts, with a switch between modes:

- **macOS**: about 80 system shortcuts and a guide to how macOS works.
- **QLab**: QLab 5 default shortcuts (from Figure 53's documentation) and a guide to running shows.

Each mode has **Learn** (shortcuts light up on a drawn keyboard), **Practice** (press the real keys), **Quiz** and **Guide**, with its own colours and progress.

Built with [Tauri 2](https://tauri.app): a small Rust program that shows the trainer page in a native Mac window.

## Download and install

1. Open the **Releases** section on the right of this page and download the newest `.dmg`.
2. Open the `.dmg` and drag **Shortcut Trainer** into **Applications**.
3. The first time, macOS blocks the app, because it isn't signed with a paid Apple Developer account. Open it anyway:
   - Try to open the app once and close the warning.
   - Go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway** next to Shortcut Trainer.
   - If macOS instead says the app "is damaged", open Terminal and run:
     `xattr -cr "/Applications/Shortcut Trainer.app"`
4. After that it opens normally. Right-click its Dock icon → **Options → Keep in Dock** to keep it there.

The app works offline.

## Progress on all your Macs

- **iCloud sync:** progress is saved to `iCloud Drive/Shortcut Trainer/progress.json`, so every Mac signed in to your Apple ID gets the same progress. It syncs when the app opens, when you come back to its window, and every minute. If two Macs change the same shortcut, the newest change wins. The first time, macOS may ask to let Shortcut Trainer use iCloud Drive: click **Allow**.
- **If iCloud Drive is off**, progress is kept on that Mac only (`~/Library/Application Support/com.ivertalyot.shortcuttrainer`). A local backup is always kept there too.
- **Progress code:** click **Progress and sync**, then **Copy code**. On another device, paste it under **Load a progress code**. Loading only adds learned shortcuts; it never removes any.

## Updates

The app checks GitHub for a newer release each time it opens. When there is one, a banner offers **Update now**: the app downloads the new version, checks its signature, installs it and restarts itself. Your progress is kept. You can also check by hand under **Progress, sync and updates → Check for updates**.

If a one-click update ever fails, the banner switches to **Download update**, which downloads the `.dmg` instead.

### Update signing (one-time setup)

Updates are signed, so the app only installs releases built by this repository. The build needs the private signing key as a repository secret:

1. Go to **Settings → Secrets and variables → Actions → New repository secret**.
2. Name: `TAURI_SIGNING_PRIVATE_KEY`. Value: the whole contents of `shortcut-trainer.key`.
3. Keep a backup of `shortcut-trainer.key` somewhere safe, such as a password manager. Never commit it. If it is lost, make a new key pair, put the new public key in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`), and install the next version by hand once.

## How it is built

Every push to `main` makes GitHub build the app on a Mac (see `.github/workflows/build.yml`):

1. Installs Rust and the Tauri tools.
2. Makes all app icon sizes from `app-icon.png`.
3. Builds one app for both Apple Silicon and Intel Macs.
4. Puts the `.dmg` in a release named after the version.

You can follow a build in the **Actions** tab. It takes about 10–15 minutes.

## Updating the app

| What to change | Where |
|---|---|
| Shortcuts, guide cards, a new mode | `src/index.html`, in the `MODES` list near the top of the script |
| Colours of a mode | `src/index.html`, the `:root[data-mode=...]` style lines |
| Window size, app name | `src-tauri/tauri.conf.json` |
| App icon | replace `app-icon.png` (1024 × 1024 px) |

**For every new release, raise the version number** in both `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml` (for example `1.0.0` → `1.1.0`). The release is named after the version, so a new number makes a new release.

### Adding a mode

Add one entry to `MODES` in `src/index.html`, next to `mac` and `qlab`:

```js
logic:{name:'Logic Pro',dot:'#f5a623',store:'macsc.known.logic',guideTab:'Logic guide',
  sub:'…', note:'…', gintro:'…',
  S:[ ['Category','cmd+r','Record','Optional tip'] ],
  G:[ ['Card title','Short intro.',['Tip one','Tip two']] ] }
```

Then add a colour line in the styles, like the QLab one: `:root[data-mode=logic]{…}`.

## Building on your own Mac (optional)

Needs [Rust](https://rustup.rs), Node.js and the Xcode Command Line Tools.

```sh
npm install
npm run tauri icon app-icon.png   # once
npm run tauri dev                  # run it
npm run tauri build                # make the .app and .dmg
```
