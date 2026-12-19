---
name: nomi-design-taste
description: NomiBot visual taste, layout restraint, surface cleanliness, Crew identity, and pixel-level quality bar for GPUI desktop and CMP mobile.
---

# NomiBot Design Taste

Before designing, restyling, or reviewing any NomiBot screen, drawer, dialog, card, or chat block, apply these principles alongside `design-system` and `design-audit`.

## Core Principles

- **Calm, crisp surfaces:** Use `NomiTokens` Dark & Light OKLCH ramps with subtle hairline borders (`t.border`, `t.border_strong`). Avoid muddy mid-greys, stark high-contrast chat bubbles, heavy nested shadows, or washed-out translucent preview boxes.
- **Minimalist, non-duplicated chrome:** Never duplicate search bars, titles, or redundant actions across headers, rails, and drawers. Keep the workspace focused on one inset Stage plus at most one right-side drawer (Console or Inspector, hidden by default and mutually exclusive).
- **Crew identity first:** Always say **Crew** in user-facing copy where it fits. Render Crew avatars with live bare polar shapes (`nv_mascot`, `nv_agent_shape`, `nv_mascot_cluster`) from `shapes.rs` — never box mascots behind arbitrary square frames.
- **Scannable, structured chat blocks:** Break complex tool runs, diffs, approvals, plans, selections, citations, voice messages, and memory notes into dedicated cards (`src/ds/blocks/`) with clear header, body, status badge, and compact footer actions.
- **Smooth, responsive interaction:** Virtualize threads with `gpui::list(ListState)`, paginate history, cache polar points, and cull off-screen canvases so scrolling stays responsive.
- **Zero-tolerance visual hygiene:** Eliminate double borders, overlapping cards, collapsed topbar titles, clipped glyphs, edge-grazing controls, and raw `{:?}` enum or internal error leaks.
- **Mobile companion parity (`mobile/`):** Keep touch targets comfortable (`>= 44dp`), gestures predictable, and remote-control status unmistakable (connected/reconnecting/queued offline).
