# cheevo

cheevo's command line: a slim `main` (docs/ARCHITECTURE.md §1.2) over `cheevo-app`. It prints
for scripts and pipes; the interactive frontend is `cheevo-tui`. The
[root README](../../README.md) shows its use.

May depend on: `cheevo-app`, `cheevo-config`, `cheevo-core`, `cheevo-steam`; restricted
libraries: `clap`, `tracing-subscriber` ([crates/README.md](../README.md)).

- `cli/`: the arguments. `logger/`: the logs, on stderr.
- `app/`: runs a command over the `Steam` port and writes to the `Write` it is given.
- `terminal/`: questions to the user (`Ask`), a script in tests.

`cheevo unlock` asks before it sends anything; without a terminal it needs `--yes`.
