# cheevo-tui

cheevo in a terminal: the interactive frontend, on `cheevo-app` (the use cases) and
`cheevo-tui-ui` (the design system). It draws and reads input; it holds no domain rules. The
[root README](../../README.md) lists its keys.

May depend on: `cheevo-app`, `cheevo-config`, `cheevo-core`, `cheevo-steam`, `cheevo-tui-ui`;
restricted libraries: `clap`, `ratatui`, `tracing-subscriber`
([crates/README.md](../README.md)).

Exit codes: 0 quit; 1 the terminal failed; 2 no terminal, bad usage or config.

Modules, in layers (docs/ARCHITECTURE.md §4.1):

- `app/`: checks for a terminal, resolves the settings, starts Steam on its worker, runs the
  loop, restores the terminal. `cli/`, `logger/` (to a file only).
- `ui/`: the loop (`Screen`, `run`) and `input/` (keys). The key source and the clock are
  injected, so the loop is tested without a terminal or waiting.
- `screens/`: `Screens` is what the loop drives: it hands keys to the screen that shows and the
  worker's events to the one they are for. Each of `login/`, `games/` and `achievements/` is
  Elm-like: `mod.rs` is its state and what keys do, `view_model/` a pure function from the
  state to a plain struct, `view/` draws that struct and nothing else.
- `widgets/chrome/`: the border, title, status line and hints every screen has.
