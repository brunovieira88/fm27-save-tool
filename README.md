<div align="center">

<img src="src-tauri/app-icon.svg" alt="FM27 Save Tool icon" width="112" height="112">

# FM27 Save Tool

**A desktop editor for Football Manager 27. It shows hidden player attributes, searches every player in your save, and edits your career while the game is open.**

<p>
  <a href="https://github.com/brunovieira88/fm27-save-tool/releases/latest">
    <img src="https://img.shields.io/badge/DOWNLOAD-Windows%20installer-248A3D?style=for-the-badge&labelColor=1D1D1F" alt="Download the Windows installer" height="32">
  </a>
</p>

[![Version](https://img.shields.io/github/v/release/brunovieira88/fm27-save-tool?label=version&color=248A3D)](https://github.com/brunovieira88/fm27-save-tool/releases)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS-1D1D1F)](#what-it-does)
[![Backend](https://img.shields.io/badge/backend-Rust-B7410E?logo=rust&logoColor=white)](src-tauri)
[![App](https://img.shields.io/badge/app-Tauri%202-24C8DB?logo=tauri&logoColor=white)](src-tauri)
[![Interface](https://img.shields.io/badge/interface-JavaScript-F7DF1E?logo=javascript&logoColor=F7DF1E)](ui)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

[What it does](#what-it-does) ·
[Install](#install) ·
[Use](#use) ·
[Limits](#limits) ·
[License](#license)

</div>

---

The app is in Portuguese and English.

> Unofficial tool, not affiliated with Sports Interactive or SEGA. Football Manager is their trademark. You need your own copy of the game.

## What it does

| | Windows | macOS |
|---|:---:|:---:|
| Make a copy of a save with all attributes visible | ✓ | ✓ |
| Search and filter players | ✓ | ✓ |
| Edit players in the open game | ✓ | ✓ |
| Transfer players between clubs | ✓ | Untested |
| Squad, people, staff, clubs, national teams and competitions | ✓ | – |

**In the open game you can change:**

- **Players:** attributes, positions, ability and contract.
- **Transfers:** move a player to another club, with an optional fee.
- **Squad:** shirt numbers and registration, at any time of the season.
- **Player state:** fitness, morale, injuries, bans and complaints. Attributes can be frozen.
- **People and staff:** personal details, relationships, contracts and loans, or trade two staff members between clubs.
- **Clubs:** balance, budgets, reputation, colours, facilities, stadium, pitch, captains and records.
- **National teams and competitions:** reputation, colours, captains, playing style, some rules and records.

Changes made in the open game can be undone from the app until you load another career or close the game.

## Install

Download the installer from [Releases](https://github.com/brunovieira88/fm27-save-tool/releases):

- **Windows:** the `.exe` in the latest release.
- **macOS (Apple silicon):** the `.dmg` in v0.3.0. Newer versions have no macOS installer yet.

The app is not signed, so your system warns you the first time:

- **Windows:** click **More info**, then **Run anyway**.
- **macOS:** go to System Settings > Privacy & Security and click **Open Anyway**.

## Use

### See the attributes

1. Save and close FM27.
2. Open the app and press **Show attributes**.
3. In FM27, load the new save ending in `(attributes visible)`.

Your original save is not changed.

### Edit the open game

1. In FM27, save your career under a **new name**, so you always have a way back.
2. Press **Open FM27 with editor**. On Windows, if FM27 is already open, the app connects by itself.
3. Leave the game on one screen while you edit.
4. Save in FM27 to keep the changes.

Some screens in the game only show new values after you advance a day.

## Limits

- Editing writes to the game's memory. A game update can stop it from working until the app is updated.
- Records change only their value, not who holds them or the date.
- A few values are saved by the game but not shown on any screen we found, so their effect is not confirmed: extra officials, seated only, minimum pitch size, national playing style, and country and federation values.

## License

[MIT](LICENSE)
