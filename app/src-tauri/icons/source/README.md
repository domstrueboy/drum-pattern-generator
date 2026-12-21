# App icon sources

Two beamed 8ths in the app's notation colours (hi-hat ✕, kick, snare) on Navy,
picked by the user on 2026-12-21.

| File | What |
|---|---|
| `icon.svg` / `icon.png` | The icon, 1024 px: desktop, and Android's legacy icon |
| `android-fg.svg` / `.png` | Android's adaptive foreground: the notes, scaled to 78% so they sit in the 66 dp safe circle |
| `android-bg.svg` / `.png` | Android's adaptive background: the Navy gradient |
| `icon.json` | The manifest for `pnpm tauri icon` |

After editing an SVG, render it to a 1024 px PNG (transparent for the
foreground), then run `pnpm tauri icon src-tauri/icons/source/icon.json` in
`app/`. Delete the `icons/ios/` folder it writes, since there's no iOS build.
