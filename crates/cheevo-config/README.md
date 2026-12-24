# cheevo-config

cheevo's settings, resolved the same way by every frontend: a flag, else the config file's key,
else the default (docs/ARCHITECTURE.md §3).

May depend on: no workspace crate; restricted libraries: `dirs`, `toml`
([crates/README.md](../README.md)).

- [`config`](src/config/mod.rs): finds and reads `config.toml` into a `FileConfig`; an unknown
  key is an error.
- [`settings`](src/settings/mod.rs): `Settings::resolve(flags, file)`.

[`examples/config.toml`](../../examples/config.toml) has every key with its default; a test
keeps it so.
