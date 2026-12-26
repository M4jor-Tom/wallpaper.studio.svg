# src/blueprint

Guidance for any coding agent working in this directory. `CLAUDE.md` is a
symlink to this file; the root `AGENTS.md` covers the whole generator.

**`ship` is a solid, not linework.** The hull is tiled by four translucent facets whose *fill steps* carry the relief; the ship's own gradients live in the glyph, not in `build_svg`'s `defs`, because they have exactly one consumer. `icon.rs`'s `the_ship_is_a_folded_solid` checks the facets still tile the hull *by area*, so the cloak cannot move the silhouette, and it asserts against `ico_ship()` alone — matched against a whole page, the lattice supplies polygons that satisfy those patterns by chance. Why the facets are lit and valued the way they are is argued in `ico_ship`'s docstring; read it there.

**`matrix` rain — nothing moves.** The characters are anchored by `x`/`y` and never translate; the *lighting* travels. Every cell of a column holds one glyph fixed at generation, and all of them run the same `fill-opacity` keyframes offset by one cell-time, so the head advances into a fresh character while those behind dim in place. Animating a transform instead would slide the characters across the canvas — the one thing this effect must not do, and what `matrix.rs`'s `the_rain_lights_a_column_without_moving_anything` guards. The layer sits between the lattice and the halo circle, so the halo *subtracts* it around the icon exactly as it subtracts the lattice; there is no icon-exclusion code and there should not be. The remaining design (one rotated group, upright counter-rotated glyphs, `--o`/`--t`/`--d` inheritance, the t=0 resting attribute) is argued in `pat_matrix`'s docstring — read it there rather than restating it here.

**Triangle invariant** — every hexagon is either a *holder* (owns one edge as a triangle base) or an *intersector* (a triangle tip pokes in), never both, pierced at most once. This is what keeps triangles few, non-overlapping, and out of the icon zone. `trihex.rs`'s `roles_are_exclusive_and_the_centre_is_clear` checks it.

**`closeopen` occlusion trick** — SVG does no occlusion culling, so each window `display:none`s itself for exactly the span its opaque blind covers it (measured large frame-rate/memory wins). The window's off-span and its blind's shut-span are both derived from ONE constant (`blind_phase`); do not split them or a window will desync from its blind.
