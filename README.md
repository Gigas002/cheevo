# cheevo

Unlock Steam achievements from the terminal: pick a game, choose achievements, unlock them.
`cheevo-tui` is the terminal UI, `cheevo` the command line for scripts.

Unlocking an achievement is a change to your Steam account that cheevo can't undo. Valve
doesn't endorse tools like this one; use it at your own risk, and not in games where
achievements matter to others. Achievements that only a game's servers may set are marked
`[!]` and left alone.

## Install

```sh
cargo install --locked --git https://github.com/Gigas002/cheevo cheevo
cargo install --locked --git https://github.com/Gigas002/cheevo cheevo-tui
```

cheevo needs a Secret Service keyring (gnome-keyring, KeePassXC ...): it keeps its Steam token
there and never in a file.

## The terminal UI

```sh
cheevo-tui
```

To look around first, `cheevo-tui --demo` has made-up games and achievements: no sign-in,
nothing is read from or sent to Steam, and what you unlock is locked again the next time.

The first start shows a QR code to scan with the Steam app on your phone. To sign in with a
password instead, run `cheevo login --user <ACCOUNT>` once: both programs share the login.

| Where | Keys |
| ----- | ---- |
| Any list | `↑` `↓` `PgUp` `PgDn` `Home` `End` |
| Games | `/` search, `Enter` open, `r` reload, `q` quit |
| Achievements | `Space` choose, `a` choose all, `u` unlock the chosen, `l` only locked, `r` reload, `q` back |

`u` lists what will be unlocked and sends nothing before you press `y`.

## The command line

```sh
cheevo login                        # by QR code; --user <ACCOUNT> for a password
cheevo games portal                 # find a game's app ID
cheevo achievements 620 --locked    # its achievements, with their API names
cheevo unlock 620 ACH.WAKE_UP       # asks first; --yes doesn't
cheevo unlock 620 --all
cheevo logout                       # revokes the token at Steam
```

Exit codes: 0 done, 1 it failed, 2 bad usage or config.

## Two ways to unlock

| `unlock_via` | How | Needs |
| ------------ | --- | ----- |
| `"network"` (default) | over cheevo's own connection to Steam | nothing more |
| `"steamclient"` | through the running Steam client, as the game itself would | the client running, online and on the same account; not the Flatpak or Snap one |

With `"steamclient"`, Steam shows you as playing the game for a moment. Games and
achievements are read over the network either way.

## Configuration

`~/.config/cheevo/config.toml`, read by both programs; [`examples/config.toml`](examples/config.toml)
has every key with its default.

| Key | Default | Flag |
| --- | ------- | ---- |
| `unlock_via` | `"network"` | `--via` |
| `steam_dir` | the usual places | `--steam-dir` |

`--config <FILE>` reads another file, `--no-config` none. `cheevo --verbose` logs to stderr,
`cheevo-tui --log-file <FILE>` to a file.

cheevo keeps the signed-in account's name in `~/.local/state/cheevo` and Steam Guard's machine
tokens in `~/.cache/cheevo`.

## Development

```sh
scripts/gates.sh       # every check CI runs: fmt, typos, crate rules, deny, clippy and tests x3, docs
scripts/gates.sh quick # fmt, clippy and tests at the default level only
scripts/stress.sh 20   # every test binary 20 times in parallel
```

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) describes the layout and the rules;
[`crates/README.md`](crates/README.md) the crates and what each may depend on.

## Credits

[SamRewritten](https://github.com/PaulCombal/SamRewritten) (GPL-3.0-only) showed how the Steam
client's library is used on Linux. The login and the Steam protocol come from
[gaki](https://github.com/Gigas002/gaki)'s crates. cheevo isn't affiliated with Valve.

## License

GPL-3.0-only, see [LICENSE](LICENSE).
