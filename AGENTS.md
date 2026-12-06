# Echo Well development guide

## Designing a build

Start with the [puzzle-combat loop](https://github.com/kjun1/echo-well/discussions/28). Use *deck* for the editable supply of pieces or components. Use *build* for that supply together with character abilities, relics and passives. A supply edit changes future draws; an ability can change how a landing resolves or what it does to an actor. Test those changes separately before attributing an effect to their combination. Hold the board policy, opposing encounter, unlocks and raw draw seed constant, and record the pieces actually delivered. Show a move whose value changes, not just a larger score.

- Distinguish board state and turn resolution from effect conditions, effect order, and the rules a build owns. Treat character starting conditions, stage objectives, carryover between encounters, and unlocks between runs separately: who changes each state, and when? These distinctions do not require separate crates or a general-purpose DSL.
- A 6-column, 12-row board, vertical pairs, flipping, and three-stone echoes belong to the current ruleset. Share only the mechanics that another build actually needs. It is still open whether Echo belongs to a character, a mode, the starting build or the pool of rules that can be acquired. Do not organize play around drawing a hand of action cards.
- For rules that fire together, define their scope, order, and behavior when they target the same stone. For chains that create or transform stones, explain why resolution ends: for example, a resource decreases every wave or a rule can fire only a limited number of times. Results must not depend on wall-clock time, hash iteration order, or ECS query order.
- When introducing run and reward choices, have the headless runtime accept and replay those choices just as it does board actions. Check that Godot, the CLI, and bots see the same legal actions and public information. Describe future features in design discussions; document playable features in the [player guide](docs/PLAY.md).

See the [mechanics research](https://github.com/kjun1/echo-well/discussions/14), [conceptual model](https://github.com/kjun1/echo-well/discussions/15), and [migration and evaluation plan](https://github.com/kjun1/echo-well/discussions/16) for context. Record the conditions and results of a new experiment in the relevant discussion and issue.

The [supply and rules design track](https://github.com/kjun1/echo-well/discussions/24) is separate from its implementation issues. Take a play question into a concrete comparison, then return the evidence, limitations and design decision to the discussion.

## Connecting a placement to a performance

- Keep deck composition, draws, combat targeting, applied HP/status changes, enemy actions and rewards in the headless world. Report the resolved cause and outcome: a compacted board and a score delta alone cannot explain who acted or why. Godot interprets those facts; it never computes a hit or grants a reward from a sprite callback.
- Follow the [independent art and motion direction](https://github.com/kjun1/echo-well/discussions/29), not the alpha HUD as a style guide. Start 16:9 studies near a 3:5 puzzle/character split. Judge original pixel poses, expression and timing in motion at play size, with the preview and enemy intent readable during a cascade. A large moving still is not a substitute for character animation.
- Use jazzy UK garage, 2-step and garage house for atmosphere. Treat chill-breakcore as a visual reference. Test the same replay muted or with different music timing: input, ticks, clear resolution and combat outcomes must not change.
- Preserve the released Classic and Expedition journals. Before introducing combat or deck changes that alter replay semantics, identify the new contract and test it separately. Keep the game playable without art, and use identical resolved events to review the Godot scene.

## Changing the current ruleset

- [model.rs](src/model.rs) defines the board, stones, actions, observations, landing, clears, and column compaction. Keep it independent of ECS, transport, and Godot.
- [runtime.rs](src/runtime.rs) owns one Bevy World per game. Apply input and gravity before locking, resolving clears, and spawning. Advance simulation time in accepted action ticks and draw randomness from the seeded generator. Rendering and wall-clock time never determine a board state.
- [expedition.rs](src/expedition.rs) owns the experimental run, stage targets, reward eligibility and carryover. Keep stage-local counters separate from acquired effects. Preserve both classic and expedition journal semantics when changing goals, draw order or rewards. The [experiment runner](src/experiment.rs) compares builds through accepted public actions.
- [protocol.rs](src/protocol.rs) owns the session and its journal of accepted actions. [main.rs](src/main.rs) connects both the CLI and WebSocket transport to the same request handler. Keep ECS entities private. When changing the contract, update the [protocol reference](docs/protocol.md) and its consumers.
- [Bots](src/bots.rs) evaluate placements on copies of the public board and send the same actions a human can use. [Godot](frontend/) handles input, rendering, audio, and transient effects. It does not decide collisions or award points.
- Before making a change that alters the result of an existing journal, decide how to version the rules and replay old games. Preserve the [reference journal](scenarios/cascade-replay.json); replacing fixtures or expected values alone does not demonstrate compatibility.

## Run and verify locally

Match CI with Rust/Cargo 1.100.0 and Godot 4.5.1. Use the dependencies in Cargo.lock.

```sh
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
target/release/echo-well scenario scenarios/cascade.json
./play.sh --headless --script res://smoke.gd
./play.sh --headless --script res://ui_smoke.gd
./play.sh
```

Use rustfmt and Clippy for Rust, and reuse the existing rule implementations. Write documentation, code comments, and user-facing text in English. Give Python modules, classes, functions, and methods Google-style English docstrings. Explain the meaning of arguments, results, and exceptions where applicable. Keep published identifiers stable.

When reporting a bug, include the seed, number of stone types, ruleset version, action sequence, and expected and observed states. Exercise fixes through the normal game interface in a scenario or test. For a change to the display, inspect the rendered screen as well as testing input.

Before tuning balance, record a hypothesis. Compare policies on the same seeds and with the same stopping conditions. After a release build, `python3 scripts/evaluate.py` reproduces the [baseline aggregates](tests/data/evaluation.json). Compare survival, chains, and policy differences as well as score. Record what you kept or rejected and why in Discussions. If tuning used the existing holdout group, validate the result on fresh seeds.

## Working on GitHub

1. Use [Discussions](https://github.com/kjun1/echo-well/discussions) for questions, alternatives, design decisions, experimental conditions, and interpretation. Keep formal contracts, test data, and the player guide shipped with the game in the repository.
2. When work is actionable, open an [issue](https://github.com/kjun1/echo-well/issues) with its purpose, scope, and acceptance criteria. Link it to the originating discussion in both directions. Note dependencies and reproduction conditions where relevant. Add the issue to the [project board](https://github.com/users/kjun1/projects/2) for status and priority, and use a milestone for a shared outcome.
3. Create a branch for each distinct change and use Conventional Commits subjects. In the PR, link related issues, explain the decision, report what you tested, and identify unverified environments. Use `Closes #123` (with the actual issue number) when the PR fulfills its acceptance criteria. Confirm CI passes before merging.
4. Record verification results and links to artifacts in the relevant issue, and move its project item to Done when complete. Take any new design decision back to Discussions.

## Releasing

Keep the package versions in Cargo.toml and Cargo.lock in sync. Use a prerelease identifier such as `1.0.0-alpha.2` for an alpha. To test packaging locally on Linux x86_64, run `./scripts/package-linux.sh`. It checks the official Godot ZIP against its SHA-512 digest and writes the archive and a SHA-256 checksum to `dist/`. Keep build artifacts out of Git.

1. In the release issue, record supported environments, major changes, and anything incomplete or unverified. Confirm CI on main and identify the commit to release.
2. Tag that commit with `v` followed by the package version and push only the new tag. The [release workflow](.github/workflows/release.yml) tests the build, reproduces the balance baseline, and launches the extracted game before publishing the verified archive and checksum to [Releases](https://github.com/kjun1/echo-well/releases). Mark prereleases separately from stable releases.
3. Describe changes and limitations specific to the version in its release notes. Download the published archive again, verify the checksum, run the chain scenario, and test Godot connectivity and input. Record the results in the release issue and milestone. If a published artifact needs correction, cut a new version.
