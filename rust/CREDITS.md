# Credits

RustLauncher is a Rust port of [Flow Launcher](https://github.com/flow-launcher/flow.launcher).
It is not an official Flow Launcher release and is not endorsed by the Flow Launcher project.

## Original work

- **Flow Launcher** — Copyright (c) 2019 Flow-Launcher and its contributors — MIT License
  <https://github.com/flow-launcher/flow.launcher>
- **Wox**, the launcher Flow Launcher grew out of — Copyright (c) 2015 Wox contributors — MIT License

RustLauncher reuses Flow Launcher's plugin protocol, theme format, query syntax and
settings conventions, and loads existing Flow Launcher plugins unmodified from that
installation's plugin folder (read only). Those plugins remain the property of their
own authors and keep their own licenses.

RustLauncher itself is distributed under the MIT License, the same terms as the
original work. The full text is in the repository's LICENSE file.

## Third-party components

- **Slint** — UI toolkit. Licensed under the Slint Royalty-free Desktop, Mobile and Web
  Applications License, with GPLv3 and commercial options. <https://slint.dev>
- **window-vibrancy**, **global-hotkey**, **raw-window-handle** — Tauri project crates, MIT / Apache-2.0
- **serde**, **serde_json**, **dirs**, **open**, **walkdir**, **itoa**, **toml** — MIT / Apache-2.0

If you redistribute a build of RustLauncher, keep this file and the LICENSE file with it.
