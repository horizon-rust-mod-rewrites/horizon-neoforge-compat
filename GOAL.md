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

**Done as local or test-profile work (not tracker-complete):**

1. **Enum inventory for the test profile.** Done locally: pinned 21.1.248
   inventory, not an empty list. The `enums` row is still open (step 16).
2. **Stock configuration on the test profile.** Done locally for the tasks a
   stock server sends. Config files, data maps, and hosted proof are later.
3. **Test-only play.** Done against a scripted peer.
4. **The plug.** Public register / send / receive API exists.
5. **Scripted plug proof.** Throwaway pair under `tests/`. A real loopback
   echo against a server is still operator-gated. Not `fixture-join`.
6. **Test-profile empty world.** One retained loopback run stayed through
   spawn and decoded chunks, on the test profile only. That is not semantic
   items, blocks, or entities (steps 20–22) and not a production join.

**Not done. This is the rest of the 68 points. Do these in order.**

7. **Do not treat the tip finish edit as this step.** `negotiation.rs` can
   move Configuring to Play, but `Loader::finish_configuration` still fails
   the epoch and the engine latch for a shipped build is still there. Leave
   that alone. Production finish is step 29, after the rows it depends on.
8. **`routing` (2).** Finish the inventory of every required 21.1.248
   payload and task, both directions. Registration is not authority.
   Unsupported required behavior still terminates.
9. **`owner` play half (4).** One owner through play as well as
   configuration: play split both ways, play-phase accounting, generic
   prepared jobs. Configuration-only proof does not close this row.
10. **`split-authority` (2).** Both directions from the selected setup and
    real host handlers, including play. No inferring a grant from
    registration alone.
11. **`transport-budgets` (3).** Connection-wide budgets and idle expiry in
    play, not only configuration.
12. **`transport-runtime` (3).** Real ingress and emission, awaited write
    completion, failure closes the socket and resets the loader with no ack.
13. **`java-split` (2).** Pinned Java split comparison for both directions,
    including bad and oversized frames. Query/setup differentials do not
    count.
14. **`config-files` (3).** Bounded server-config task. Apply only known
    names. Refuse semantics the host cannot enforce.
15. **`data-maps` (3).** Real data-map inventory, reply, and host apply.
    "None mandatory on stock" does not close the row.
16. **`enums` (3).** The test-profile inventory is not this row. Host enum
    semantics, equality, and a hosted run of that exact source are.
17. **`host-flags` (3).** Feature flags tied to what the host actually
    implements, not a hand-written empty set.
18. **`task-order` (2).** Full task graph: required-handler failure,
    duplicates, out-of-order, timeout, epoch reset. No silent ack.
19. **`content-transaction` (4).** One supported content inventory, applied
    both ways or refused, with rollback. A decoded chunk is not this.
20. **`items` (4).** Item stacks and data components, inbound and outbound,
    with round-trip tests.
21. **`blocks` (5).** Block states, chunks, and palettes, both directions,
    including unsupported content. The empty-world chunk decode is not this.
22. **`entities` (3).** Entity types and metadata, both directions.
23. **`recipes-tags` (4).** Recipes, tags, menus, and any remaining
    content-bearing path implemented or explicitly rejected.
24. **`resource-semantics` (2).** Known packs and datapacks mean the host
    actually implements them. A matching hash is not enough.
25. **`launcher` (2).** A real opt-in entry point a person can run, keeping
    the explicit profile across reconnect, transfer, and reconfiguration.
    No vanilla fallback.
26. **`baseline-join` (3).** The production client, not the test profile,
    joins an isolated 21.1.248 server and stays through an empty-world spawn.
    Retained log, exact versions. Not the user's server.
27. **`fixture-join` (3).** The throwaway pair under `tests/` round-trips one
    channel on that isolated server. Still no helper mod on a real server,
    and still not Create, Ponder, or Sable.
28. **`live-lifecycle` (2).** Timeout, malformed, unsupported, mid-write
    failure, and clean reconnect. No stale state. Compression and encryption
    included.
29. **`finish-proof` (2).** Only here may the remaining production finish
    refusal be removed, and only after steps 8–28 pass on one exact source
    with a retained rerun. Still 21.1.248 only.
30. **Rewrite readiness (4).** `adapter-api`, `fixture-example`,
    `release-repro`, `scope-review`. 100/100 means ready to begin separate
    mod projects. It does not rewrite them.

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
