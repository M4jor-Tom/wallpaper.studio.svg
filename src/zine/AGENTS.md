# src/zine

Guidance for any coding agent working in this directory. `CLAUDE.md` is a
symlink to this file; the root `AGENTS.md` covers the whole generator.

**Zine rules that bite** (the contract is `docs/moods/zine/README.md`):
- **No SVG `filter` anywhere in zine output.** The sticker outline is geometry (a paper stroke under each shape, a translated spot copy beneath). The rainbow and lens flow use *colour keyframes*, not `hue-rotate`: the filter was measured and cost frames.
- **Reduced motion rests on bare markup.** With every animation removed the picture is the clean print: board horizontal, head centred, sunburst and snow where they start, and elements that exist only in motion (glint, breath) invisible. `zine::css` ends with the reduced-motion rule.
- **Per-feature CSS.** A zine rule and its keyframes ship only when its feature is on in the scene, and every class and keyframe starts with `z`. That is why adding a feature never moves an earlier golden.
- **Park markup.** `zgoggles` and the `zlensg` wrapper have no CSS rules but are part of the byte-pinned park SVGs. Keep them unless the artwork itself changes.
- **Own RNG streams.** Zine geometry draws from `"summit:{seed}"`, `"treeline:{seed}"` or `"snow:{seed}"`, never `"trihex:{seed}"`, so an icon, a setting or an overlay never moves a mountain.
