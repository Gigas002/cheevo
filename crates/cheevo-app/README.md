# cheevo-app

cheevo's use cases, shared by the command line, the TUI and any later frontend, and the
**ports** they run on: what a test can't use for real sits behind a small trait with a real
implementation and a hand-written fake (docs/ARCHITECTURE.md §7.7).

May depend on: `cheevo-core` ([crates/README.md](../README.md)).

- [`steam`](src/steam/mod.rs): the `Steam` port (sign in and out, the library, achievements,
  unlocking) and `FakeSteam`. The real one is `cheevo-steam`.
- [`unlock`](src/unlock/mod.rs): `library` and `unlock`, which reads the state, sends what is
  locked, and reads again to say what Steam really unlocked.
- [`demo`](src/demo/mod.rs): `Demo`, a made-up `Steam` to try a frontend with, account and network
  untouched.
- [`worker`](src/worker/mod.rs): the use cases on a thread, for a frontend with a loop:
  requests go in, events come out (the `Jobs` port).
- [`qr`](src/qr/mod.rs): a QR code as lines of text.
- [`clock`](src/clock/mod.rs): the `Clock` port, `SystemClock` and `ManualClock`.

```rust
use cheevo_app::{steam::FakeSteam, unlock};
use cheevo_core::Selection;

let outcome = unlock(&mut FakeSteam::default(), 480, &Selection::All)?;
println!("unlocked {}", outcome.unlocked.len());
# Ok::<(), cheevo_app::Error>(())
```
