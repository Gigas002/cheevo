# The crates

Every crate of the workspace, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first.
`scripts/check_crates.py` (the `crates` gate) checks every manifest against the table and
the diagram below, so neither can drift from the code. The layers and why they exist are in
[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) §1 and §14.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph frontends [Frontends: binaries]
        cli[cheevo: the command line]
        cheevo_tui[cheevo-tui: the terminal UI]
    end
    subgraph ds [Design system: no domain logic]
        cheevo_tui_ui[cheevo-tui-ui]
    end
    subgraph steam [Steam]
        cheevo_steam[cheevo-steam: the Steam port, for real]
        cheevo_steamclient[cheevo-steamclient: the running client's library]
    end
    cheevo_config[cheevo-config: config file, settings]
    cheevo_app[cheevo-app: use cases, ports]
    cheevo_core[cheevo-core: domain, no IO]

    cli --> cheevo_app
    cli --> cheevo_config
    cli --> cheevo_core
    cli --> cheevo_steam
    cheevo_tui --> cheevo_app
    cheevo_tui --> cheevo_config
    cheevo_tui --> cheevo_core
    cheevo_tui --> cheevo_steam
    cheevo_tui --> cheevo_tui_ui
    cheevo_steam --> cheevo_app
    cheevo_steam --> cheevo_config
    cheevo_steam --> cheevo_core
    cheevo_steam --> cheevo_steamclient
    cheevo_app --> cheevo_core
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `cheevo-core` | | | |
| `cheevo-app` | `cheevo-core` | | |
| `cheevo-config` | | | `dirs`, `toml` |
| `cheevo-steamclient` | | | `libloading` |
| `cheevo-steam` | `cheevo-app`, `cheevo-config`, `cheevo-core`, `cheevo-steamclient` | | `dirs`, `gaki-steam-session`, `gaki-steam-stats`, `gaki-steam-vent`, `gaki-steam-vent-proto` |
| `cheevo` | `cheevo-app`, `cheevo-config`, `cheevo-core`, `cheevo-steam` | | `clap`, `tracing-subscriber` |
| `cheevo-tui-ui` | | | `ratatui` |
| `cheevo-tui` | `cheevo-app`, `cheevo-config`, `cheevo-core`, `cheevo-steam`, `cheevo-tui-ui` | | `clap`, `ratatui`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  command line, a file format or a backend. Each may appear only in the crates that list
  it; every other library (`serde`, `thiserror`, `tracing` ...) is free to use by the rules
  of ARCHITECTURE.md §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `gaki-steam-session`, `gaki-steam-stats`, `gaki-steam-vent`, `gaki-steam-vent-proto`,
  `libloading`, `ratatui`, `serde_json`, `toml`, `tracing-subscriber`
  <!-- restricted:end -->
  A project adds its own (a GUI toolkit, a database driver) to this list when it adopts
  them.
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Concern | Owner | Never in |
| ------- | ----- | -------- |
| Games, achievements, what a selection unlocks | `cheevo-core` | anything with IO or UI |
| Use cases (the library, unlocking and checking it), the ports (`Steam`, `Clock`), the worker thread, the QR code as text | `cheevo-app` | the core, the frontends (they call it) |
| The config file, the settings and their precedence | `cheevo-config` | the use cases |
| The login, the connection, Steam's messages, where the login is kept | `cheevo-steam` | anything above it |
| `steamclient.so`, `unsafe` code, the child process | `cheevo-steamclient` | every other crate |
| The command line: its arguments, questions, output | `cheevo` | libraries |
| The terminal's look and reusable widgets, no domain logic | `cheevo-tui-ui` | it never sees `cheevo-core` or `cheevo-app` |
| The terminal frontend: its screens, its widgets that know the domain, the loop, input | `cheevo-tui` | the core, the design system |

**Headless first**: everything the project does runs without a UI (the core and the use
cases), so the command line, tests and any tool share it, and every frontend shows the same
behaviour.
