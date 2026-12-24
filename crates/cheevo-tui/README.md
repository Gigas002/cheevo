# cheevo-tui

cheevo in a terminal: the interactive frontend, on `cheevo-app` (the use cases) and
`cheevo-tui-ui` (the design system). It draws and reads input; it holds no domain rules.

May depend on: `cheevo-app`, `cheevo-core`, `cheevo-tui-ui`; restricted libraries: `ratatui`
([crates/README.md](../README.md)).

```sh
cheevo-tui        # ↑/k more, ↓/j less, r reset, q or Esc quit, Ctrl-C quit
```

Exit codes: 0 quit; 1 the terminal failed; 2 no terminal (`error: cheevo-tui needs a
terminal`).

Modules, in layers (docs/ARCHITECTURE.md §4.1):

- `app/`: checks for a terminal, sets it up, runs the loop, restores it.
- `ui/`: the loop (`Screen`, `run`) and `input/` (keys). The key source and the clock are
  injected, so the loop is tested without a terminal or waiting (`testing.rs`'s scripted
  keys and `cheevo_app::ManualClock`).
- `screens/<name>/`: a whole screen, Elm-like: `mod.rs` is its state and what keys do;
  `view_model/` is a pure function from the state to a plain struct (`HomeVm`), tested
  without a terminal; `view/` draws that struct and nothing else, tested with ratatui's
  `TestBackend` from a view model built by hand. The template has one, `home`.
- `widgets/<name>/`: pieces that know the domain, built from `cheevo-tui-ui`'s atoms and
  molecules, each with `Props`, a pure `props(...)` and `render`: `counter_panel`.

As it grows it takes the binary modules of ARCHITECTURE.md §4.2 (`cli/`, `config/`,
`settings/`, `logger/` to a file, since the screen has no room for logs).

Features: `extra` (forwards `cheevo-app/extra`).
