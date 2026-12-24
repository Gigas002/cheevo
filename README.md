# cheevo

Unlock Steam achievements from the terminal

## Install

```sh
cargo install --path crates/cheevo
cargo install --path crates/cheevo-tui
```

## Usage

```sh
cheevo --help
cheevo-tui           # the terminal UI
```

## Development

```sh
scripts/gates.sh       # every check CI runs: fmt, typos, crate rules, deny, clippy and tests x3, docs
scripts/gates.sh quick # fmt, clippy and tests at the default level only
scripts/stress.sh 20   # every test binary 20 times in parallel
```

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) describes the layout and the rules;
[`crates/README.md`](crates/README.md) the crates and what each may depend on.

## License

GPL-3.0-only, see [LICENSE](LICENSE).
