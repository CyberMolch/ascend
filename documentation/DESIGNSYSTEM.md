# ASCEND-Designsystem

ASCEND nutzt das Designsystem, das Impulse bereits hat: das Kit **tweak-ui**. Jede Farbe, jeder Schatten und jede Größe entsteht dort aus wenigen Reglern („Knobs“) einer Theme-Datei; alle Bedienelemente (Schaltflächen, Schalter, Eingabefelder, Dropdowns, Suchfeld, Karten, Tabellen, Navigation, Statusanzeigen, Tooltips, Dialoge, Kontextmenüs, Ladezustände, Fehlermeldungen) lesen nur diese Tokens. ASCEND definiert sein Design deshalb an genau einer Stelle: der Vorgabe `ascend` in `tweak-ui/theme/presets/ascend.json` (Patch `patches/tweak-ui/0001-ascend-preset.patch`). So bleiben alle Haupt- und Unterseiten konsistent, und keine Ansicht braucht eigenen Farbcode.

## Farben

| Rolle | Wert | Knob / Quelle |
|---|---|---|
| Primärfarbe (dezentes Stahlblau) | `#7094C4` | `accent` |
| Hintergrund | `#EDF1F6` | `overrides.page` |
| Primäre Schrift | `#19222E` | `overrides.text` |
| Sekundäre Schrift | ≈ `#626B78` | abgeleitet: `text_2`/`text_3` aus Text und `contrast` 1.0 |
| Kacheln, Panels | ≈ `#F7F9FC` | abgeleitet: Seite + `lift` 1.0 (helle Panels heben sich zum Weiß) |
| Aktive Navigation / Auswahl | ≈ `#D4E4F6` | abgeleitet: `accent.soft` (Akzent als Wäsche) |
| Inaktive Schaltflächen | ≈ `#E8ECF2` | abgeleitet: `neutral` mit `tint` 0.35 (Grau mit etwas Stahlblau) |
| Positiver Status | `#639B50` | `overrides.success` |
| Neutraler Status | ≈ `#969DA8` | abgeleitet: `text_4` |
| Warnungen | `#C3A15D` | `overrides.warning` |
| Fehlermeldungen | `#B85D5D` | `overrides.danger` |
| Information | `#7094C4` | `overrides.info` |

„≈“: Das Kit errechnet diese Töne in OKLCH aus den Quellfarben, statt sie einzeln festzuschreiben. Weicht ein Ton sichtbar von der Master-Referenz ab, wird er über die Knobs (`tint`, `lift`, `contrast`) oder eine weitere Quellfarbe nachgezogen, nicht in einer Ansicht.

## Form und Tiefe

| Eigenschaft | Wert | Wirkung |
|---|---|---|
| `style` | `soft` | weiche Zeichen statt HUD-Großbuchstaben |
| `caps` | `captions` | Großbuchstaben höchstens in Beschriftungen kleiner Elemente |
| `radius` | 14 px | größte Rundung; jede kleinere ist ein fester Anteil davon |
| `surface` | `glass`, `veil` 0.72, `frost` 18 px, `lens` 6 px | dezente Glasflächen mit weichen Schatten |
| Dialoge, Menüs | `pop_veil` 0.88, `pop_frost` 20 px | lesbar über allem |
| `stage` | `clean` | ruhiger Hintergrund mit sehr leichtem Akzentschimmer |
| `density` | `comfortable` | 4-px-Raster für Abstände |
| `motion` | `reduced` | keine unnötigen Animationen |

## Typografie

| Eigenschaft | Wert |
|---|---|
| Schrift | `system-ui` (unter Windows Segoe UI) |
| Grundgröße | 14.5 px; alle Textstufen skalieren damit |
| Monospace | JetBrains Mono (mitgeliefert) |
| Ersatz für CJK | Microsoft YaHei UI; je Sprache zusätzlich die Schriften aus `locales/languages.json` |

## Wortmarke und Zeichen

- Zeichen: Gipfel-A mit niedrigerem Grat, weiß auf Stahlblau-Kachel (`branding/ascend-mark.svg`); einfarbig als `Icon::Logo` in der App, über `accent.fg` eingefärbt.
- Wortmarke: „ASCEND“ in der Titelrolle, 16 px, Laufweite 0.16; „Game Control Suite“ in Sekundärschrift.

## Remote-Oberfläche (Smartphone)

`web/panel/src/index.css` spiegelt dieselbe Palette als CSS-Variablen (`--deck-bg`, `--deck-surface`, `--deck-fg*`, `--deck-success/warning/danger`) und Tailwind-Farben (`ink`, `surface`, `danger`, `warning`). Der Akzent kommt weiterhin von der App (`Hello.accent`), wie bei Impulse.

## Anpassen

Ein Nutzer kann jeden Wert unter **Einstellungen > Design** ändern, eigene Looks speichern und zu „Standard“ (ASCEND) zurückkehren. Für Entwickler zeigt `IMPULSE_KNOBS='{"radius":10}'` in einem Debug-Build eine Abweichung, ohne sie zu speichern; die Galerie von tweak-ui (`cargo run --release` in `tweak-ui`, `TWEAK_KNOBS='{"extends":"ascend"}'`) zeigt jedes Bedienelement mit dem ASCEND-Look.
