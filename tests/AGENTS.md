# tests

Guidance for any coding agent working in this directory. `CLAUDE.md` is a
symlink to this file; the root `AGENTS.md` covers the whole generator.

*Is the render well-formed?* `tests/configs.rs` builds every config in `params::valid_configs` (every background × icon × overlay, plus each zine setting on a fixed base) and asserts the invariants below, alongside the `#[test]` functions in `src/`.

*Is it unchanged?* `tests/golden.rs` re-renders those same configs and compares bytes against `tests/golden/<sha512 of the SVG>/`, each config kept beside the `<sha512 of the SVG>_background.svg` it renders. One rule covers both files — each is named by the sha512 of its own bytes, exactly as written — so `sha512sum` reproduces every name unaided. The SVG is kept, not just its hash, so a failure reports the first differing byte instead of only a moved hash. `tests/configs.rs` and `tests/golden.rs` both enumerate from `params::valid_configs` rather than each carrying its own loop. The contract is **at most one config per distinct picture (no two configs render the same SVG), with every setting reached at least once**, not a full cross product: zine settings are sampled one at a time on a fixed base, and a setting with no visible effect is valid but never listed. So a new axis cannot reach one surface and miss the other — add an enum value and both sweeps grow. Test data is committed alone: a `test(golden): …` commit holds only `tests/golden/`, and the code commit before it must leave the golden test reporting `missing:` lines only, never `changed:` or `stale:`. It fails on any byte that moves, so `regenerate_the_corpus` is `#[ignore]`d and must be asked for by name; read the diff first — a golden change you did not intend is the regression.

```sh
nix develop --command cargo test --test golden -- --ignored regenerate_the_corpus   # ONLY after an intended visual change
```
