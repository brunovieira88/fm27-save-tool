# FM27 Save Tool

Unofficial tool, not affiliated with Sports Interactive or SEGA.

Creates a copy of a Football Manager 27 save with player attributes visible. Your original save is never changed. Hidden attributes, such as consistency, stay hidden.

## Features

- **Show attributes:** writes a new copy of a save in which player attributes are visible.
- **Search and filters:** find players by name, club or country, filter by position, add conditions on attributes, and sort by any value. The app only shows what is stored in the save and changes nothing.
- **Live editor (macOS only):** edit a player while the game is running, and restore the original values at any time.

## Usage

1. Save and close FM27.
2. Open the app. The most recent save opens automatically. To use another one, pick it from the list next to the search box.
3. If the attributes are hidden, press **Show attributes**.
4. In FM27, load the new save, whose name ends with `(attributes visible)`.

### Live editor (macOS only)

1. Close FM27, then start it with the **Open FM27 with editor** button and load your career.
2. Press **Edit** on a player's page.
3. Changes show up in the game after you advance one day, and are only kept in the save once you save the game.
4. Use **Restore original** or **Restore all** to go back to the previous values while FM27 is still open.

Use it in single-player careers only.

## First launch

The app is not signed with a paid certificate, so your system shows a warning.

- **macOS:** try to open the app, then go to System Settings > Privacy & Security and choose **Open Anyway**.
- **Windows:** in the SmartScreen warning, choose **More info** and then **Run anyway**.

## Status

Personal project, not intended for public release.

| Platform | Show attributes and search | Live editor | Tested with a real save |
| --- | --- | --- | --- |
| macOS | Yes | Yes | Yes, FM27 27.0.0+2486695 |
| Windows | Yes | No | Not yet |

Installers for both platforms (Windows `.exe`, macOS `.dmg`) are built by GitHub Actions when a tag like `v0.1.0` is pushed, and attached to the private GitHub release. The workflow can also be run by hand from the Actions tab.

## Development

```sh
npm install
cargo test --workspace
FM27_SAVE="/path/to/save.fm" cargo test -p fm_save --release -- --ignored --nocapture
npm run dev
npm run install-app   # macOS only: builds the app and installs it in /Applications
```

The scripts in `reference/` document the original method.
