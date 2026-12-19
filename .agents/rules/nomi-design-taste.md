---
trigger: always_on
description: NomiBot visual taste, surface craft, Crew identity, and design audit standards.
---

# NomiBot Design Taste (Always Apply)

Before designing, restyling, or reviewing any NomiBot UI screen, drawer, dialog, card, or chat block, read `AGENTS.md`, `.agents/skills/nomi-design-taste/SKILL.md`, `.agents/skills/design-system/SKILL.md`, and `.agents/skills/design-audit/SKILL.md`.

Key non-negotiables:
- Use `NomiTokens` (`rust/crates/nomibot-desktop/src/ds/tokens.rs`) for all colors with Dark & Light parity — no raw hex scattered in views or blocks, no muddy washes, no heavy double borders.
- Minimalist, non-duplicated chrome: keep the Stage clean with Console and Inspector hidden by default and mutually exclusive inside the single right-side drawer.
- Always use **"Crew"** in user-facing copy and bare polar-shape mascots (`nv_mascot`, `nv_agent_shape`, `nv_mascot_cluster`) backed by `cached_polar_points()` and viewport culling.
- Keep threads paginated and virtualized with `gpui::list(ListState)` and use `nv_scroll_y` / `nv_scroll_y_stretch` with `.flex_shrink_0()` on cards and turns so nothing overlaps or lags.
- Keep plain human copy everywhere (never leak raw `{:?}` enum dumps, internal error codes, or stack traces).
- Audit changes using `.agents/skills/design-audit/SKILL.md` and report honestly what was verified vs. visually unverified.
