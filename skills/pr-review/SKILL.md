---
name: pr-review
description: Review a slay-the-crypt pull request with two independent adversarial reviewers and a validator that checks their findings and applies the ones that hold up. Use when a PR is opened or someone asks for one to be reviewed, and before merging a PR that has not been through it. Covers briefing the reviewers, the validator's accept/reject rules, applying fixes test-first on the PR branch, and verifying with just ci.
---

# PR review

Every PR gets **two adversarial reviewers**, then **one validator**. Reviewers
only report. The validator is the only one that turns findings into commits.

Why: one reviewer misses things, and some of its findings are wrong. Two
reviewers with different emphases widen coverage, and the validator keeps
unchecked findings from being applied as they are.

## Roles

| Role               | Does                                                             | Never                                                     |
|--------------------|------------------------------------------------------------------|-----------------------------------------------------------|
| Orchestrator (you) | Briefs the agents, relays results, answers the user              | Re-runs a review it delegated, or applies findings itself |
| Reviewer A, B      | Read the PR and report ranked findings                           | Edit, commit, push, or comment on GitHub                  |
| Validator          | Reproduces each finding, rejects or applies it, verifies, pushes | Applies a finding it could not reproduce                  |

Launch both reviewers in one message so they run concurrently. Launch the
validator when both have reported.

## 1. Brief the reviewers

A reviewer knows only its brief, so the brief carries everything it needs.

- **The code, not your conclusion.** Point it at the PR (`gh pr diff <N>`, or
  `git diff origin/main...HEAD` in the PR's worktree) and the files it touches.
  Don't hand it your view of what is wrong: a reviewer given a hypothesis
  tends to return it confirmed.
- **Different emphases, free range.** Give each reviewer a different emphasis so
  they don't duplicate each other, and let both report anything they find.
  A split that works:
  - **A, correctness against the design:** read every PRD requirement the PR
    implements or cites (`arkouda section <prd-id>`) and every ADR it relies
    on. Look for wrong behaviour, missing edge cases, mechanics implemented
    without their qualifying clause, and tests a wrong implementation would
    also pass (crypt-way §2: nearest wrong answer, broken symmetry, mutation as
    the oracle).
  - **B, design and code quality:** types that admit illegal states, guesses
    encoded as facts, missing or misused std traits, dead fallbacks, positional
    bool flags, visibility, module and plugin seams, half-finished changes
    across layers (crypt-way §3). Bevy-specific: system ordering that relies
    on luck instead of explicit `.before`/`.after`/sets or chains, systems
    gated on the wrong state or run condition, queries that conflict or that
    should use `With`/`Without` filters, misuse of change detection,
    `Resource` where a component belongs (or the reverse), entities that are
    spawned but never despawned on state exit, and `unwrap` on a query that a
    legal game state can leave empty.
- **Read-only.** Say so explicitly: no edits, commits, pushes, or PR comments.
- **The project's conventions,** so they aren't flagged: no backward
  compatibility, PRD requirement citations in comments (`combat FR-004`),
  inline `mod tests` and never `tests.rs`, private submodules along real seams,
  one Bevy plugin per feature area, no micro-optimisations without a
  measurement.
- **Verify before reporting.** Every claim is checked against the code: all call
  sites before "this parameter is always `Some`" or "this flag is always
  `false`", the PRD text before "the design says".
- **Report format.** A ranked list, most valuable first, capped (about 15). Each
  item gives `file:line`, the current code, the proposed change, a concrete
  failure scenario or the class of defect it removes, and **clear win** or
  **judgment call**.

## 2. The validator

Give the validator both reports verbatim, the PR number, and the PR's worktree.

For each finding:

1. **Reproduce it.** Read the code and the requirement. For a behaviour claim,
   write the test that would show it. A finding the validator cannot reproduce
   is **rejected**, and the reason is recorded.
2. **Judge it against the crypt way.** The design wins over the code, the tests
   and the reviewer. The solution closest to the design beats the smallest
   diff. A finding that only fits around the code as it is, or that adds a
   compatibility shim, is rejected.
3. **Merge duplicates.** When both reviewers found the same thing, it is one
   finding, and the more precise of the two descriptions is kept.
4. **Defer only features, never defects** (crypt-way §1, *Defer features, never
   correctness*).
   - **A defect gets fixed.** If the game gets a mechanic wrong, skips a
     clause, or ignores something its content does, the defect is fixed. Fix
     it in this PR when it belongs here. When it is older than this PR, report
     it to the orchestrator as a defect that needs its own PR now. It never
     becomes an issue.
   - **Other findings can become issues.** A real finding about a missing
     feature, tooling or polish can become a follow-up issue rather than being
     silently dropped. Ask the orchestrator before opening one.

Applying what survives:

- **Behaviour changes go test-first.** Write the test, watch it fail for the
  reason the finding gives, then fix (crypt-way §2). A refactor the existing
  suite pins needs no new test, and the commit says so.
- **Work in the PR's worktree** under `.worktrees/`, on the PR's own branch.
  Never in the main checkout.
- **One commit per finding or per tight group of them,** with a message that
  says what the change buys. No attribution trailers.
- **Carry each change through every layer it touches** (data, components,
  systems, plugins, UI, assets) in the same commit.
- **If a fix needs an ADR,** create it with `arkouda new` (`use-arkouda`) in the
  same commit. Ids are slugs from the title, so parallel agents don't collide
  as long as their titles differ.
- **Verify with `just ci`** before pushing. There is no CI, so the local run is
  the only gate. Give each worktree its own `CARGO_TARGET_DIR`: worktrees
  sharing one link each other's builds. Check `git status` is clean afterwards,
  and `git add` new files before trusting the run.
- **Push to the PR branch.**

The validator's report:

| #   | Finding (reviewer) | Verdict  | Commit / reason                         |
|-----|--------------------|----------|-----------------------------------------|
| 1   | … (A)              | applied  | `abc1234`                               |
| 2   | … (B)              | rejected | the query is filtered at `combat.rs:42` |
| 3   | … (A, B)           | deferred | follow-up: …                            |

It ends with the `just ci` result for the pushed head.

## 3. Report to the user

Relay the validator's table, the commits it pushed, and the `just ci` result.
Say which findings were rejected and why, and which were deferred. The agents'
reports are not shown to the user, so anything that matters has to be in your
reply.

## Scaling down

When the user asks for a single reviewer on one dimension ("have a subagent
review the ECS design"), run just that reviewer with the brief from §1. Report
its findings and don't apply them. Applying a reviewer's findings without
validation is never the default.
