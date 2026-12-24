# cheevo-steamclient

Unlocks achievements through the running Steam client's `steamclient.so`, as a game does.
cheevo's only crate with `unsafe` code; it knows nothing of the rest of cheevo.

May depend on: no workspace crate; restricted libraries: `libloading`
([crates/README.md](../README.md)).

- `find_library`: the library of an installed Steam.
- `unlock`: starts the calling program again with a hidden argument and `SteamAppId` set, tells
  it what to unlock, and returns what it answered.
- `run_if_worker`: that second process's part. **A program that calls `unlock` must call this
  first in `main`.**
- `sdk/`: the interfaces themselves. All achievements are set before anything is stored, so
  one that isn't accepted leaves the account unchanged; an account other than the expected
  one, or an offline client, is refused before that.

The tests run against a fake library made of Rust functions with the same tables. The real one
isn't used in tests.
