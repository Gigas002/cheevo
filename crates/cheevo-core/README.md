# cheevo-core

cheevo's domain. No IO (no files, terminal, network, clock or environment) and no UI, so every
frontend shares it and its tests need nothing but values.

May depend on: no workspace crate ([crates/README.md](../README.md)).

- [`game`](src/game/mod.rs): a `Game`, and `search` over a library.
- [`achievement`](src/achievement/mod.rs): an `Achievement` as the account has it, and whether
  it can be unlocked.
- [`plan`](src/plan/mod.rs): what a `Selection` (by name, or all) comes to: what to unlock,
  what is unlocked already, or why it can't be done.
- [`text`](src/text/mod.rs): text from Steam made safe to print.
