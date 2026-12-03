# Product goal

Read this before `NEXT_AGENT.md`, `AGENTS.md`, `README.md`, or `docs/HANDOFF.md`.
Where those disagree with this file, this file wins. Older checkpoints are
history. This file changes the goal only. It does not make the client able to
join, and it awards no tracker points. **32/100. CANNOT JOIN.**

## What to build

A Horizon client that can connect to a **Minecraft 1.21.1 / NeoForge 21.1.248**
server, and a stable plug so a later Horizon mod can exchange that mod's own
messages with the NeoForge copy of the same mod already running on the server.

The server keeps its normal NeoForge mods. This repository does not install a
helper mod on that server. Create, Ponder, Sable, and the other rewrites stay
separate projects. They call the plug. They do not each grow their own
connection layer, and they do not require this layer to be redesigned. Grow the
plug only when a message cannot be carried at all.

21.1.248 is the only supported build. Do not claim another 21.1.x build works.
Do not test against the user's auto-updating server.

## Who may enter the world

The client a person would run must keep **both production finish refusals**
until the exit checklist at the bottom is proven on 21.1.248. Do not remove
them as a shortcut.

Tests may go further. A test-only profile may complete configuration and enter
play. That profile must be impossible to select by accident from the production
client.

A throwaway pair may live only under `tests/`. It proves one custom channel. It
is not shipped, and it is not put on a real server.

## Work in this order

32/100 is the tracker in `COMPATIBILITY_PROGRESS.md`, not "step 7 of 7".
Steps 1–6 below are local or test-profile work. They do not earn those points.
Do not add another no-point owner regression, timer, or opted-out codec unless
it is the current step.

**Server rule.** A step marked **No server** is unit tests, a scripted peer,
pinned Java, or the existing hosted CI. Do not start Minecraft for it.
A step marked **Server** needs an isolated NeoForge **21.1.248** only, empty
world, EULA accepted only in that server's own directory, nothing committed.
Not the user's server. Give those steps to the agent that has a server.
Hosted GitHub Actions is not a Minecraft server.

**Done as local or test-profile work (not tracker-complete):**

1. **Enum inventory for the test profile.** Done locally. **No server.**
   The `enums` row is still open (step 16).
2. **Stock configuration on the test profile.** Done locally. **No server.**
3. **Test-only play.** Done against a scripted peer. **No server.**
4. **The plug.** Public API exists. **No server.**
5. **Scripted plug proof.** Scripted pair is done. **No server** for that.
   The leftover live echo (`live_loopback_echo_…`) is **Server**, and it is
   optional. It is not `fixture-join` and it does not block steps 8–25.
6. **Test-profile empty world.** One loopback run already happened.
   **Server, already run.** Do not repeat it to start step 8. It is not
   semantic content and not a production join.

**Not done. This is the rest of the 68 points. Do these in order.**

7. **Leave the tip finish edit alone.** **No server.** Production finish is
   step 29.
8. **`routing` (2).** **No server.** Every required 21.1.248 payload, both
   directions. Registration is not authority. Unsupported required behavior
   still terminates.
9. **`owner` play half (4).** **No server.** Play split both ways,
   play-phase accounting, generic prepared jobs. Configuration-only proof
   does not close this row.
10. **`split-authority` (2).** **No server.** Both directions from the
    selected setup and real handlers, including play. Do not infer a grant
    from registration alone.
11. **`transport-budgets` (3).** **No server.** Connection-wide budgets and
    idle expiry in play, not only configuration.
12. **`transport-runtime` (3).** **No server.** TCP in the engine tests is
    not a Minecraft server. Awaited writes. Failure closes the socket and
    resets the loader with no ack.
13. **`java-split` (2).** **No server.** Both directions, including bad and
    oversized frames. Query/setup differentials do not count.
14. **`config-files` (3).** **No server.** Known names only. Refuse semantics
    the host cannot enforce.
15. **`data-maps` (3).** **No server.** "None mandatory on stock" does not
    close the row.
16. **`enums` (3).** **No server.** Hosted CI of the exact source, not a live
    world. Equality and host semantics. The test-profile inventory does not
    close this row.
17. **`host-flags` (3).** **No server.** Tied to what the host implements,
    not a hand-written empty set.
18. **`task-order` (2).** **No server.** Failure, duplicates, out-of-order,
    timeout, epoch reset. No silent ack.
19. **`content-transaction` (4).** **No server.** Both ways or refused, with
    rollback. A decoded chunk is not this.
20. **`items` (4).** **No server.** Stacks and data components, both ways.
21. **`blocks` (5).** **No server.** States, chunks, palettes, both ways,
    including unsupported content. The empty-world decode is not this.
22. **`entities` (3).** **No server.** Types and metadata, both ways.
23. **`recipes-tags` (4).** **No server.** Remaining content-bearing paths
    implemented or explicitly rejected.
24. **`resource-semantics` (2).** **No server.** A matching hash is not
    enough.
25. **`launcher` (2).** **No server.** Opt-in entry point. Keep the profile
    across reconnect, transfer, and reconfiguration. No vanilla fallback.
26. **`baseline-join` (3).** **Server.** Production client, not the test
    profile, joins isolated 21.1.248 and stays through empty-world spawn.
    Retained log. Exact versions.
27. **`fixture-join` (3).** **Server.** Throwaway pair round-trips one
    channel on that isolated server. No helper mod. Not Create, Ponder, or
    Sable.
28. **`live-lifecycle` (2).** **Server.** Timeout, malformed, unsupported,
    mid-write failure, clean reconnect. No stale state. Compression and
    encryption included.
29. **`finish-proof` (2).** **Server.** Only here may the remaining
    production finish refusal be removed, then rerun 26–28 on that exact
    source. Still 21.1.248 only.
30. **Rewrite readiness (4).** **No server**, unless the logs from 26–29 are
    missing. 100/100 means ready to begin separate mod projects. It does not
    rewrite them.

## Exit checklist

All of these are required before anyone writes that the client can join.
They are steps 26–29, not step 7:

- Stock 21.1.248 configuration completes for real, including enums, not by
  skipping tasks.
- The production client enters play on an isolated 21.1.248 server and stays
  through an empty-world spawn.
- A later mod can use the plug, proven by the throwaway test pair, without a
  server-side helper and without rewriting the connection layer.

Tracker rows still change only when that row's existing evidence rule is met.
Steps in this file do not award points.

## Still forbidden

Merging, force-pushing, rewriting individual mods, testing the user's server,
claiming 21.1.x in general, inventing a host inventory, acknowledging an
unsupported task, and treating 32/100 as closeness to joining.

Commit footer on every assistant commit: `AI-Assisted-By: {AI_NAME}`.
