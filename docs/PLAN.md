# Plan: cheevo

## Goal

Someone with a Steam account picks one of their games in a terminal, chooses achievements and
unlocks them, as with SamRewritten but without a GUI. Done: that works in the TUI and from
scripts, over either of two routes, and a GUI could be added without touching the logic.

## Decisions

Asked: how to unlock (both over the network and through the Steam client, chosen in the
config); what to edit (only unlocking achievements: no stats, schedules, relocking, import or
export); whose login (cheevo's own); publishing (a public GitHub repository, pushed to
master).

Chosen (details in [DECISIONS.md](DECISIONS.md), 2026-12-24): reading always goes over the
network; the Steam client's library runs in a child process; a blocking `Steam` port with a
worker thread; the config in a crate both frontends use.

## Interface

[README.md](../README.md) has the commands, keys, config and exit codes.

## Architecture

[crates/README.md](../crates/README.md) has the crates; the screens are sketched at the top
of `crates/cheevo-tui/src/screens/*/mod.rs`:

```text
sign in (QR) ──> games (search, Enter) ──> achievements (choose, u, y)
     ^────────── no session, or expired ─────────┘
```

## Risks and unknowns

| Risk | Outcome |
| ---- | ------- |
| Steam takes whole 32-bit stats, so a change could clear other achievements | the bits known to be set are always sent along; tested |
| Steam may take a request and not unlock | the state is read again after every unlocking, and what stayed locked is reported |
| `steamclient.so`'s interfaces are C++ tables without headers here | tested against a fake with the same layout; **not yet tried on a real client** |

## Steps

- [x] 1 The domain: games, achievements, what a selection unlocks
- [x] 2 The use cases over the `Steam` port, with a fake; the worker
- [x] 3 The config
- [x] 4 `cheevo-steamclient`
- [x] 5 `cheevo-steam`
- [x] 6 The command line
- [x] 7 The terminal UI
- [ ] 8 By hand, on a real account, with the user: sign in, list, unlock over each route

## Progress

- Steps 1-7: checked by tests, and by hand up to the QR code Steam sends, in both programs.
  Step 8 changes a real account, so it waits for the user.
