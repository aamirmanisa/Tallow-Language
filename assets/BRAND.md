# Visual identity — Tallow language repository

The README is the front page of a normative document, so the design job is hierarchy and
restraint, not decoration: one claim at the top, one accent, generous margins, and diagrams
that carry information the prose would otherwise have to repeat.

## Tokens

| Token | Dark | Light | Used for |
|---|---|---|---|
| `bg` | `#0D0C0B` | `#FBF8F2` | page/asset background |
| `panel` | `#171513` | `#FFFFFF` | diagram nodes |
| `panel2` | `#1D1A17` | `#F7F2E8` | the node that carries the answer |
| `rule` | `#2E2924` | `#E0D6C4` | hairlines, arrows, grid |
| `text` | `#F4EFE6` | `#17150F` | wordmark, node titles |
| `muted` | `#A79E8F` | `#6B6459` | tagline, secondary labels |
| `faint` | `#6E675D` | `#9A9184` | footnotes, captions |
| `accent` | `#E39B3E` | `#A35C05` | the one emphasis: tallow rendered amber |
| `ok` / `warn` | `#6FAF8A` / `#D2705C` | `#2F7A53` / `#A8402C` | accepted rows / quarantine |

Amber is the only saturated colour in the layout. If a second element needs emphasis, it gets
weight or space — not another hue.

## Type

- **Wordmark and headlines** — Lato Black, converted to outlines.
- **Labels and code in diagrams** — DejaVu Sans Mono, also converted to outlines.
- **Prose** — GitHub's own stack. The README sets no fonts: a documentation page that fights the
  reader's theme is worse than a plain one.

Outlines are the point: a viewer without Lato installed still sees the exact composition. Do not
replace an outlined label with a `<text>` element to make editing easier.

## Composition

- Hero: 1600 × 420, wordmark at ~2× the width of the tagline, footer rule carrying the three
  navigation words. Rendered at 2× the display width so it stays crisp on retina.
- Diagrams: 1500 wide, left-to-right flow, 30–40 px gutters, arrows only where direction is
  ambiguous.
- Every asset ships dark **and** light; the README selects with
  `<picture>` + `prefers-color-scheme`. Never ship a single-theme asset with a coloured
  background — it will be unreadable in the other theme.

## Inventory

| File | What it is |
|---|---|
| `lang-hero-{dark,light}.png` | README hero |
| `lang-planes-{dark,light}.png` | "One program, two planes" diagram |
| `src/*.svg` | the editable sources the PNGs are rendered from |
| `src/render.rs` | theme palette, SVG validation and PNG export |

## Regenerating

Edit the dark SVGs in a vector editor. They contain the original geometry and outlined lettering. To change lettering, edit the paths or create new outlines in the editor. The Rust tool maps the dark palette to the light palette. Running without arguments replaces the light SVGs and renders both themes with Inkscape.

From the repository root with Rust installed, verify the SVG pairs without writing files.

```console
$ rustc --edition=2021 assets/src/render.rs -o /tmp/tallow-render
$ /tmp/tallow-render --check
```

For PNG export install Inkscape and DejaVu Sans Mono, then run `/tmp/tallow-render`. Check the resulting images before committing because rendering can vary by font and Inkscape version.
