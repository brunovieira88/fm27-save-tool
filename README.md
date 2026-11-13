# FM27 Save Tool

Makes a copy of your Football Manager 27 save with player attributes visible. Your original save is never changed.

Unofficial tool, not affiliated with Sports Interactive or SEGA. Personal use only.

## Install

Download the latest installer from **Releases**:

- **Windows:** `.exe`
- **macOS:** `.dmg`

The app is not signed, so the first time you open it:

- **Windows:** click **More info**, then **Run anyway**.
- **macOS:** go to System Settings > Privacy & Security and click **Open Anyway**.

## Use

1. Save and close FM27.
2. Open the app and press **Show attributes**.
3. In FM27, load the new save ending in `(attributes visible)`.

You can also search and filter players in the app.

To edit players while the game is running, press **Open FM27 with editor**. On Windows, if FM27 is already open, the editor connects by itself.

## Development

```sh
npm install
npm run dev
cargo test --workspace
```
