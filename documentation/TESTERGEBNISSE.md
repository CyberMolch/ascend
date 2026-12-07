# Testergebnisse – ASCEND 1.0.0

## Umgebung

Linux x86_64, Rust 1.97.0 stable (nur rustfmt nutzbar), Node 22 und pnpm vorhanden. **Kein Zugriff auf crates.io und npm, kein Windows SDK, kein Windows.** Folge: Weder das unveränderte Impulse noch ASCEND konnten kompiliert, getestet oder gestartet werden. Es gibt aus dieser Umgebung keine `ASCEND.exe` und keine Bildschirmfotos der laufenden Anwendung.

## Durchgeführt

| Prüfung | Ergebnis |
|---|---|
| Beide Repositories geklont, Commits festgehalten (`68be616`, `e7c27f9`) | ok |
| `rustfmt --check` (Edition 2024, Projektkonfiguration) über **alle** geänderten `.rs`-Dateien beider Repositories – prüft Syntax und Format, nicht Typen | ok, 0 Abweichungen |
| Python-Nachbau von `i18n::sync`, `lock`, `changed` (`crates/i18n/src/sync.rs`); zuerst gegen den Originalstand geprüft: `lock(en.ftl) == en.lock` und alle 16 Übersetzungen unverändert synchron | Nachbau exakt |
| Nach den Änderungen: `en.lock` neu, alle 16 Übersetzungen folgen `en.ftl` (entspricht dem Test `checks::texts::locales_follow_english`) | ok |
| Neue Texte: Variablen der deutschen Übersetzung = englische (`$version`, `$address`) | ok (von Hand) |
| Neue String-Literale in `crates/shell` gegen die Namensliste von `checks::captions` | ok nach Ergänzung von `option_env` und der Markennamen |
| `CHANGELOG.md`: oberster Abschnitt `1.0.0` = Workspace-Version; Überschriftenformat | ok (von Hand nach `checks::release`) |
| Dateien unter 500 Zeilen (`checks::size`) | ok (größte geänderte: 458) |
| Patch `0001-ascend-preset.patch` auf frischem tweak-ui `e7c27f9` (`git apply --check`) | ok |
| Gesamt-Patch `patches/ascend-vs-impulse-68be616.patch` auf frischem Impulse `68be616` angewendet und mit diesem Stand verglichen (`diff -r`) | identisch |
| `ascend.json`, YAML der Workflows/Templates, `bash -n scripts/linux/ascend-proton` | ok |
| Logo: SVG gerendert (rsvg), PNG 16–512 px, ICO mit 16/24/32/48/64/128/256 | ok, Sichtprüfung |

## Nicht durchgeführt (ausstehend, Windows nötig)

| Phase | Was | Wie |
|---|---|---|
| Build | `cargo build --release --locked`, `pnpm build` | CI-Workflow oder [BUILD.md](BUILD.md) |
| Automatische Tests | `scripts\check.ps1` (fmt, Clippy `-D warnings`, alle Tests, `pnpm verify`) | lokal; CI deckt `checks`, `updater`, `i18n`, `remote`, `journal`, `tray` und Clippy ab |
| Funktionsvergleich (Phase 5) | jede Zeile der [Funktionsmatrix](FUNKTIONSMATRIX.md) in Impulse 0.9.0 und ASCEND nebeneinander | Checkliste unten |
| Sichtprüfung (Phase 6) | `scripts\smoke.ps1 ascend` gegen die Master-Referenz; 1920×1080, 2560×1440, 3440×1440, 3840×2160; Skalierung 100/125/150/200 %; Mindestgröße 1024×640 | sobald die Designbilder vorliegen |

## Checkliste Funktionsvergleich (Phase 5)

Für jeden Punkt: in Impulse ausführen, in ASCEND ausführen, Ergebnis vergleichen.

- [ ] Erster Start: Hinweis, Zustimmung, Sprache Deutsch, Look „Standard“ (hell)
- [ ] Komponenten herunterladen, WebView2-Hinweis, Anmeldung (Fehler- und Erfolgsweg)
- [ ] Bibliothek: Spiele aller installierten Launcher, Suche (Strg+K), Spiel hinzufügen, Seitenleiste ziehen/ausblenden
- [ ] Start mit Trainer; Verbinden mit laufendem Spiel; als Administrator neu starten
- [ ] Mods: Schalter, Regler, Zahl, Auswahl, Aktion; Favoriten; Collections speichern/laden; Notizen
- [ ] Hotkeys: belegen, Konflikt, nur aktives Spiel, Import; Statusleiste
- [ ] Overlay über dem Spiel und im Spiel; Docks verschieben; Zahnrad-Tasten; Minimap und Zoom
- [ ] Karte: Live-Position, Pins, Gruppen, Ansichten, Pack exportieren/importieren, Teleport, Import aus Wand
- [ ] Fernsteuerung: Handyzugriff an, QR koppeln, Gerät widerrufen, Firewall-Freigabe (Regel „ASCEND remote panel“), Oberfläche hell
- [ ] Plugins, Ressourcen leeren, Sounds, Sprache wechseln/exportieren, Design ändern und zurück auf Standard
- [ ] Infobereich: Öffnen, Trainer stoppen, Overlay, Beenden; Schließen in den Infobereich
- [ ] Info: Zustand „kein Update-Kanal“ ohne `ASCEND_REPO`; mit `ASCEND_REPO` Prüfung gegen das eigene Repository
- [ ] Impulse und ASCEND nacheinander auf demselben PC: getrennte Datenordner, keine gegenseitige Einzelinstanz-Sperre
- [ ] Log, Absturzabbild, Hilfe und Touren (F1)
