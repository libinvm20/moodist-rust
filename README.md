<div align="center">
  <img src="/assets/banner.png" alt="Moodist Logo Banner" />
  <h2>Moodist 🌲</h2>
  <p>Ambient sounds for focus and calm.</p>
  <br/>
</div>

---

Moodist is a desktop app for Windows, built with a Rust backend (Tauri) and a React/Astro interface.

## Features

- 84 curated ambient sounds you can layer into custom soundscapes.
- Smooth fade transitions on play/stop and sleep timer shutdown.
- Shareable mixes with a copy/paste share code.
- Presets to save, rename, delete, and instantly reapply mixes.
- Built-in binaural beat and isochronic tone generators.
- Built-in breathing exercise, Pomodoro, countdown, todo, and notepad tools.
- Runs fully offline; all sounds are bundled with the app.
- Open-source.

## Development

### Prerequisites

- [Node.js](https://nodejs.org) 24+ and [pnpm](https://pnpm.io) 12+
- A [Rust](https://rustup.rs) toolchain and the WebView2 runtime
  (preinstalled on Windows 10/11)

### Commands

```bash
pnpm install        # install frontend dependencies
pnpm desktop:dev    # run the desktop app in development
pnpm desktop:build  # build the Windows installer (NSIS)
```

The UI is built with Astro and rendered by the Tauri webview. The Rust side
lives in `src-tauri/` and handles the window, tray icon, single-instance
behavior and native dialogs.

### Upstream updates

The original web app lives at [remvze/moodist](https://github.com/remvze/moodist).
The **Sync upstream** GitHub Action runs daily: it merges upstream into an
`upstream-sync` branch and opens a pull request for review. If the merge
conflicts, it opens an issue instead so you can resolve it locally.

Sound files live in `public/sounds/` and are bundled with the frontend, so the
app works fully offline.

## Credits

- Original Moodist by [Maze ✦](https://github.com/remvze)
- Rust desktop edition by [libinvm20](https://github.com/libinvm20)

## License

This project is licensed under the **MIT License** - see the [LICENSE](LICENSE) file for details.

### Third-Party Assets

Some sounds used in this project are sourced from third-party providers and **are subject to different licenses**:

- Sounds licensed under the **Pixabay Content License**: [Pixabay Content License](https://pixabay.com/service/license-summary/)
- Sounds licensed under **CC0**: [Creative Commons Zero License](https://creativecommons.org/publicdomain/zero/1.0/)
