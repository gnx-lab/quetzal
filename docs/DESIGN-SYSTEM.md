# QUETZAL / Visual & interaction framework

**Design direction:** Signal at the edge. Technical confidence with an editorial, light-first interface. Quetzal is the sole product brand. Visual symbols describe behavior; they do not suggest live metrics or a security certification.

## 1. Brand and language

- Category: Governed edge infrastructure.
- Main headline: **Own the execution.**
- Secondary promise: **Run with autonomy. Retain authority.**
- Commercial vocabulary: Execution, Governance, Connectivity (private service access), Interaction, Integration, Delivery. Browser workspace is a capability, not the brand.
- Private service access exposes selected services through authorized device connections. It is not a claim of full-device tunneling, network-wide routing or a replacement for session egress control.
- Prefer capability → outcome → boundary → evidence. Avoid inherited project names, protocol-as-product branding, made-up KPIs and implied certification. The separate technical annex retains upstream names for source traceability.
- The site and repository README use the same Quetzal mark, stored in `local/logo.png`. The standalone Project 360° embeds those PNG bytes.

## 2. Visual tokens

[`local/brand.css`](local/brand.css) defines the shared palette, typography and timing. All three presentations open in light mode regardless of the system theme. Dark mode is an explicit choice and resets on reload. Project 360° embeds the theme assets; the two Spanish presentations load them from the same folder.

**Soft Mineral / Luminous Signal** — quiet, natural surfaces with localized energy. The light palette keeps its existing identity; the dark palette moves from blue-black to green-neutral graphite. High-energy tones are reserved for primary actions, focus and illustrative network flow.

| Role | Light | Dark | Use |
|---|---|---|---|
| Canvas | `#F5F7F4` | `#202624` | Mineral background |
| Paper | `#FFFFFF` | `#29312E` | Cards and navigation |
| Soft | `#EAF0EC` | `#323C37` | Selected state and explanatory panels |
| Ink | `#172B2A` | `#E0E7E1` | Headlines and body |
| Muted | `#4E6663` | `#ADBDB3` | Supporting content |
| Line | `#D3DFDA` | `#46534C` | Rules and structure |
| Accent / execution | `#006B60` / `#2B7060` | `#A2CDBB` | Identity and execution |
| Edge signal / action | `#BCE875` | `#C5ED91` | Primary action |
| Luminous mint | `#008A78` | `#78E7D3` | Flow, focus and tiny signal markers |
| Governance / amber | `#8A6029` | `#E2BD8A` | Policy and caveats |
| Connectivity / sky | `#126F89` | `#A0D1E5` | Private access and network capabilities |
| Interaction / iris | `#765A89` | `#D0BDE0` | Operator interaction |
| Integration / slate blue | `#4D648E` | `#B4C5ED` | SDK and control integration |
| Delivery / olive | `#626F36` | `#C5D39D` | Packaging and distribution |

**Signal discipline:** Use the expanded category palette on small labels and fine rules, not full colored cards. Use luminous mint for moving paths, focus and small markers; use lime for primary action. Category colors are redundant with labels. Avoid neon headings, full-surface glows and decorative flicker. Dark network motion is intentionally slower (3.6–4 seconds). A restrained halo is limited to tiny signal markers and action hover. The topology is illustrative, not live telemetry.

Type: system UI sans-serif for the editorial hierarchy, system monospace for technical labels and chapter numbering. No remote fonts. Headline scales are fluid (`clamp()`); use tight tracking on major titles and regular body rhythm (1.65 line-height). No excessive glow, metallic gradients or decorative motion. Dark body text and accents must remain legible against the reading surfaces.

Spacing: base 4/8 px rhythm with practical 10/12/16/22/24 px component gaps. Section padding scales 28–76 px on desktop and 17 px horizontal on small mobile. Cards use restrained 6–12 px corners, fine border and occasional low shadow. Reserve strong contrast for the headline and primary action, not for every box.

## 3. Layout and navigation

- Reading mode: continuous chapters, sticky side index and current chapter indicator. On smaller displays the index becomes horizontal and scrollable.
- Presentation mode: one selected chapter at a time, with vertical scrolling within longer chapters. No forced slide scaling; content stays readable.
- Direct anchors, previous/next, left/right arrows when focus is not inside an interactive control, progress, browser history and optional native fullscreen. PageUp/PageDown work in presentation mode. Escape leaves presentation mode when not in fullscreen.
- Interactive controls: capability filters, five architecture layer selectors, three network scenarios, theme and motion switches, copyable evaluation brief. The visual paths are illustrative rather than an operational dashboard.
- Breakpoints: 1150 px (compact desktop), 900 px (horizontal navigation), 620 px (single-column mobile layout). Print CSS expands chapters and capabilities for a document-like fallback.

## 4. Motion principles

| Principle | Timing | Mechanism | Intent |
|---|---:|---|---|
| Immediate feedback | 180 ms | CSS transitions on background, border, color and transform | Confirm intentional input without distraction |
| Directional continuity | 350 ms | Progress interpolation and detail change | Help the reader locate their place |
| Editorial entry | 440 ms | Opacity and 9 px translation | Establish chapter focus, without cinematic delay |
| Network flow | 2.5–2.8 s light / 3.6–4 s dark loop | SVG dashed path or CSS pulse | Explain transport conceptually; never imply live traffic |

Easing: `cubic-bezier(.2,.75,.25,1)`. Use the same timing tokens rather than one-off durations. JS controls state and CSS handles rendering. No framework, automatic chapter advance, forced parallax or continuous scroll-jacking. Respect `prefers-reduced-motion`; a toggle disables animation and smooth scrolling entirely. Motion preferences and theme are not persisted, so a new load starts light and respects the OS motion preference.

## 5. Components and implementation ownership

- `local/src/index.template.html`: semantic structure, editorial content, topology SVG, accessible controls and slots.
- `local/brand.css` and `local/theme.js`: shared light and dark tokens and theme control.
- `local/src/style.css`: Project 360° layout, components, motion and print rules.
- `local/src/app.js`: interactions, chapter state, history, keyboard, capability filters, diagram state, preferences and copy fallback.
- `local/data/product.json`: feature portfolio, highlights, architecture contracts, scenarios, market fit, proof and roadmap.
- `local/build.py`: standard-library renderer of `local/index.html` and `PRODUCT-360.md`. Published release metadata and historical source references are separate inputs.
- `local/index.html`: portable output with CSS, JS and content embedded. It needs no runtime dependencies or server; external source links need internet when opened.

## 6. Design acceptance

The prototype was exercised in Chromium at 1440×900 and 390×844 via HTML injection. That method covered chapter navigation, keyboard, theme, reduced motion, filters and diagrams; it did not establish direct file opening, native fullscreen or behavior on physical mobile devices. For the maintained site, exercise the actual `file://` document and the exported site, not injected HTML. Interface checks do not establish product or security acceptance.
