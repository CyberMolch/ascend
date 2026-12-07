# NOTICE – Herkunft und Lizenzen

## ASCEND – Game Control Suite

ASCEND ist ein abgeleitetes Werk von **Impulse** und steht unter der **GNU General Public License v3.0** ([LICENSE](LICENSE), unverändert übernommen). Wer ASCEND weitergibt, gibt den vollständigen Quellcode unter derselben Lizenz mit oder bietet ihn an (GPL-3.0, Abschnitte 4–6). Änderungen gegenüber Impulse sind in [documentation/ASCEND-CHANGES.md](documentation/ASCEND-CHANGES.md) mit Datum vermerkt (GPL-3.0, Abschnitt 5a).

| Komponente | Herkunft | Lizenz | Stand |
|---|---|---|---|
| Impulse (Programmkern, alle Crates, Remote-Panel, Übersetzungen) | https://github.com/tweak-for-me/impulse | GPL-3.0 | Commit `68be6167b7f2ee3ef7746f6ea4aff15ae23f6005` (2026-12-07), Version 0.9.0 |
| tweak-ui (`theme/`, `ui/`) | https://github.com/tweak-for-me/tweak-ui | MIT | Commit `e7c27f94564b8b4863dffe669a1664b528f6211e` (2026-12-06) + `patches/tweak-ui/0001-ascend-preset.patch` |
| GPUI-Fork (`tweak-ui/vendor/gpui-pre*`) | über tweak-ui | Apache-2.0 (`LICENSE-APACHE` je Crate) | wie tweak-ui |
| Chakra Petch, Exo 2, JetBrains Mono | `crates/shell/assets/fonts` | SIL Open Font License 1.1 (`OFL-*.txt`) | wie Impulse |
| Rust-Abhängigkeiten | crates.io, siehe `Cargo.lock` | jeweils eigene (überwiegend MIT/Apache-2.0) | `Cargo.lock` |
| Node-Abhängigkeiten des Remote-Panels | npm, siehe `web/panel/pnpm-lock.yaml` | jeweils eigene | `pnpm-lock.yaml` |

Der Patch an tweak-ui (eine neue Theme-Vorgabe `ascend` und ein Test) steht unter der MIT-Lizenz von tweak-ui.

## Marken

„Impulse“ ist der Name des Projekts von kitbyte. ASCEND nennt Impulse nur, um seine Herkunft offenzulegen; es wird vom Impulse-Autor nicht entwickelt oder unterstützt. „WeMod“ und „Wand“ sind Namen von WeMod LLC; ASCEND ist kein Produkt von WeMod LLC und liefert keine WeMod-Dateien aus.

## Logo

Das ASCEND-Logo (`branding/`, `crates/app/assets/logo.*`, `crates/shell/assets/icons/logo.svg`, `web/panel/public/favicon.svg`) wurde für ASCEND neu gezeichnet: ein stilisiertes A als Berggipfel mit einem niedrigeren Grat dahinter.
