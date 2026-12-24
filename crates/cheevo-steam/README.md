# cheevo-steam

`cheevo_app::Steam` for real: `Network`, on gaki's Steam crates. It signs in with cheevo's own
login, lists the games, reads achievements, and unlocks by the way the settings pick.

May depend on: `cheevo-app`, `cheevo-config`, `cheevo-core`, `cheevo-steamclient`; restricted
libraries: `dirs` and the `gaki-steam-*` crates ([crates/README.md](../README.md)).

- `lib.rs`: `Network` connects when first asked for something, and once more when Steam
  dropped the connection. The token is in the OS keyring; `Paths` says where the rest is.
- [`convert`](src/convert/mod.rs): Steam's answers and errors as cheevo's.
- [`unlock`](src/unlock/mod.rs): unlocking over the network. Steam takes whole 32-bit stats, so
  every bit that is set already is sent along.

Every binary calls `run_if_worker` first of all: `cheevo-steamclient` starts it a second time.
No test here reaches Steam or the real keyring.
