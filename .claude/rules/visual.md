---
paths:
  - "src/**/*.vue"
  - "src/style/**"
---

# Visual design

- The look is a dark fantasy hall: warm near-black panels, gold as the only accent, serif titles. Sober and calm, never flashy: no bright color, no saturated gradient, no decoration that carries no information.
- `style/theme.css` is the single source of the palette, the fonts, `--radius` and `--shadow`: use its variables, never a new hex or `rgba()` value. A missing value is added there, with its contrast stated in its comment.
- Contrast stays at the level `style/theme.css` documents: text at least 7:1 on the panels, the edge of anything the user operates on `--control-line` (at least 3:1), `--line` only for the frames and dividers of cards.
- Each color keeps its meaning: `--gold` for emphasis, the selected state and the primary action (`--on-gold` for text on it); `--ember` for a warning, an unsaved change or a running timer; `--red` with `--red-text` for errors, invalid fields and destructive actions; `--green` for a success or something found; `--muted` for secondary text.
- Fonts: `--font-title` (Cinzel) for titles and names, `--font-lore` (Cormorant Garamond) only for lore texts such as the slogan and the about dialog, `--font-body` for everything else, `--font-mono` for keys and code.
- A new screen or component reuses the existing card, button, banner and dialog styles before adding its own, and its mockup is validated before coding.
