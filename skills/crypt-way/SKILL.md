---
name: crypt-way
description: How slay-the-crypt is built — the design documents (PRDs and ADRs) are the specification and only an exact implementation of them is acceptable (features may be deferred, half-implemented mechanics never are), tests come first by default, and there is no backward compatibility. Use before designing, implementing, fixing or refactoring any game mechanic, system, plugin, state, UI or asset pipeline, when deciding whether a refactor is worth doing, and when changing something for speed.
---

# The crypt way

Three commitments, in order of precedence. When they pull against each other,
the earlier one wins.

1. **The design is our north star.** The game's design documents say what is
   correct, and only an exact implementation of them is acceptable. A feature
   may wait; correctness may not.
2. **Test-driven development.** A behaviour is pinned by a test that failed first.
3. **No backward compatibility.** We build the optimal design and refactor to reach it.

## 1. The design is our north star

The design lives in the arkouda collection (`use-arkouda`): PRDs under
`docs/prd/` say what the game does, ADRs under `docs/adr/` say why it is built
the way it is. The code, the existing tests and the comments are all claims
*about* the design, and any of them can be wrong. When they disagree with the
design, the design wins and the disagreement is a defect.

- **Write the rule down before you build it.** A mechanic that exists only in
  someone's head, or only in the code, has no specification. Before
  implementing a mechanic (damage, block, energy, draw, status effects, turn
  order, rewards, map generation…), find the PRD that states it. If none does,
  write or extend one first, and number its requirements (`FR-001`, `FR-002`…)
  so they can be cited.
- **Read the requirement; don't recall it.** Look it up with
  `arkouda section <prd-id>` before citing it. A remembered rule drifts from
  the written one.
- **Cite the leaf.** `combat FR-004`, not `combat`, at the implementation and at
  the test that discriminates it.
- **Non-goals are the scope.** A mechanic we skip is listed under the PRD's
  `## Non-Goals` with a reason, never silently absent.
- **Test a rule at the highest layer at which a wrong answer is observable to a
  player, and at that layer only.** If a sequence of player actions makes the
  wrong answer visible in the game's state, test it through a headless Bevy
  `App` (see §2). If it is pure arithmetic or data, it is a plain unit test on
  the function.

### Defer features, never correctness

Only the ideal implementation is acceptable. What slay-the-crypt implements, it
implements exactly as the design says. Leaving out what no content needs yet is
fine. Implementing a mechanic imperfectly is not.

- **A feature may wait.** A mechanic, card or interaction that no shipped
  content can reach waits until something needs it. It is declared in the PRD,
  not left silently absent.
- **An imperfect implementation is a defect, and it is never deferred.** That
  covers three cases:
  - content that does something the game ignores, such as a card keyword that
    no system reads;
  - a mechanic applied without the clause that qualifies it;
  - an implemented mechanic that answers an edge case wrongly, even when no
    content reaches that edge today.
  If the game implements block absorbing damage, it implements what happens to
  the damage that exceeds the block too. "No card combines these yet" is no
  excuse for a mechanic that is already half there.
- **Ask whether a player could see a result the design forbids.** Suppose a
  player uses only the content in the game and the interactions it already
  supports. Could they ever see such a result? If yes, it is a defect. If the
  case needs content or a mechanic that doesn't exist yet, it is a feature.
- **A defect found in review is fixed, not filed.** If it belongs in the PR
  under review, fix it there. If it is older than that PR, fix it in its own PR
  straight away. Defects never become follow-up issues. Follow-up issues are
  for features, tooling and polish.

## 2. Test-driven development

Default loop: **red → green → refactor.**

1. Write the test that states the behaviour. Run it. **Watch it fail, and check
   it fails for the reason you expect** — a compile error is not the red you
   are looking for.
2. Write the least code that makes it pass.
3. Refactor with the test green. See §3 for how far.

For a bug, the first commit-worthy artifact is a test that reproduces it.

### Testing Bevy code

- **Keep the rules out of the systems where you can.** A mechanic that is a pure
  function over plain data (`fn resolve_attack(attacker: &Stats, target: &mut
  Stats, amount: u32)`) is tested directly. Systems then become thin glue that
  reads components, calls the function and writes the result.
- **Test systems through a headless `App`.** Build it with `MinimalPlugins` plus
  only the plugins under test (and `StatesPlugin` when states are involved),
  never `DefaultPlugins`: no window, no renderer, no GPU. Spawn the fixture
  entities, insert the resources, send the player's input as a message, call
  `app.update()`, then query `app.world_mut()` and assert on components and
  resources.
- **Drive the frame count explicitly.** A state transition or a deferred
  command takes effect on a later update. Call `update()` as many times as the
  behaviour needs and say why in the test, rather than looping until it passes.
- **Inline `mod tests`, never a separate `tests.rs`.**

### What makes the test good

A green test proves nothing if a wrong implementation would also pass it.

- **Name the nearest wrong answer.** Every test of a mechanic says, in a
  comment, which plausible wrong implementation it rules out and how:

  ```rust
  /// Block absorbs damage before health does (combat FR-004).
  /// Wrong-answer: damage that ignores block, or block that absorbs everything.
  /// Ruled-out-by: 8 damage into 5 block leaves 0 block and costs 3 health.
  #[test]
  fn block_absorbs_damage_before_health() { /* ... */ }
  ```

- **Break the symmetry of the fixture.** Include a control the mechanic must
  leave alone. Avoid round numbers and equal values when those numbers are
  under test (damage equal to block, health equal to damage). Use two of
  whatever is being chosen: enemies, targets, cards in hand. Assert the
  quantity (`health == 37`), not a predicate that many implementations satisfy.
- **Prefer a paired test.** Same fixture, one variable changed, opposite
  outcome.
- **Mutation is the oracle.** Before opening a PR that changes game logic, run
  `cargo mutants --in-diff <(git diff origin/main...)` and state the result in
  the PR. While writing a test, scope it to the function you touched
  (`cargo mutants -f <file> --re '<fn>'`). A surviving mutant is a missing test,
  an argued-equivalent mutant, or dead code. It is never ignored.

### When test-first is not the default

TDD is how we work, not a ritual. Skipping the red step is fine when there is
no behaviour to specify first, and you say so in the PR:

- spikes and throwaway exploration — delete them, or rebuild them test-first
  before they merge;
- layout, art, animation, audio and visual polish, verified by hand with
  `just dev`;
- generated code, configuration, docs, and pure mechanical renames and moves
  that the existing suite already pins.

A behaviour change or a bug fix is never on this list.

### Verify locally

There is no CI, so the local run is the gate. `just ci` covers `cargo fmt
--check`, clippy with warnings denied, the test suite, `arkouda check` and
`skilo check`. Run it before every push.

## 3. No backward compatibility

slay-the-crypt has no external consumers to protect. The game ships from one
repository. Compatibility layers would add cost and protect nobody.

- **Aim for the optimal solution.** Design what is right for the game and the
  code as they should be, not what fits most easily around the code as it is.
- **Refactor when the value justifies it.** A refactor pays for itself when it
  removes a class of defect, makes a mechanic expressible that was not, deletes
  more than it adds, or makes a measured hot path faster (see *Measure before
  optimizing*). Say what it buys in the PR; for a structural change, record it
  with an ADR (`use-arkouda`).
- **Replace, don't deprecate.** No shims, no re-exports under old names, no
  `_v2` / `new_` / `legacy_` siblings, no feature flags keeping an old path
  alive, no `#[deprecated]`, no "kept for compatibility" comments. Change every
  caller in the same PR and delete the old thing.
- **Carry the change through every layer it touches, in the same PR:** data
  definitions, components and resources, systems, plugins, states, UI and
  assets. A component inserted and never queried, a message written and never
  read, or a variant constructed and never matched is a half-finished change,
  not a staged one.
- **Save data is migrated, not dual-read.** Once the game persists runs or
  settings, a changed shape gets a migration step and the code reads only the
  new shape.
- **Superseded tests and docs go too.** Delete a test that pins the old
  behaviour. Mark a replaced ADR or PRD superseded. Don't leave a note that the
  old way still works.

Not being afraid of refactors is not the same as churn. A refactor still needs
green tests before and after, and a reason.

### Measure before optimizing

Speed is a reason only when a measurement shows it. An optimization argued from
reading the code optimizes for content that does not exist yet.

- **Measure in a build that resembles what ships.** Dev builds use
  `opt-level = 1` for the game crate, so frame times there are not the numbers
  to quote. Measure with `cargo run --release`, or with a benchmark.
- **Before and after, on one machine.** A PR that claims a speedup quotes the
  numbers for `main` and for the branch, measured back to back on the same
  scene.
- **Ask the profiler where, not how long.** Bevy's frame-time diagnostics and a
  profiler (Bevy's `trace_tracy` feature with Tracy, or Instruments on macOS)
  say which systems take the time.
- **A new hot path gets a benchmark** in the PR that adds it.
