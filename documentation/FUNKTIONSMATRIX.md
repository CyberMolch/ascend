# Funktionsmatrix – Impulse 0.9.0 → ASCEND 1.0.0

Grundlage: Impulse `68be616` (alle Crates unter `crates/`, `web/panel`, `locales/`). Erfasst ist, was der Quellcode tatsächlich enthält. Die Spalte **Funktionsprüfung** sagt ehrlich, was geprüft ist: Diese Lieferung wurde nicht kompiliert und nicht ausgeführt (siehe [TESTERGEBNISSE.md](TESTERGEBNISSE.md)). „Logik unverändert“ heißt: kein Byte der Implementierung geändert, geprüft per `git diff` gegen `68be616`.

Legende ASCEND-Ansicht: **TB** Titelleiste · **BIB** Spieleliste (links) · **SP** Spielbereich (Banner, Mods, Karte, Sitzung) · **SL** Statusleiste · **ES** Einstellungen-Dialog (Tabs) · **OV** Overlay im Spiel · **KA** Karte (Vollbild-Dialog) · **RP** Remote-Panel (Smartphone) · **DLG** Dialog · **TRAY** Infobereich

## 1. Programmkern, Start und Fenster

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Programmstart, Komposition aller Teile | `crates/app/src/main.rs` | Registry, Wand-Quelle, Plugins, Fenster, Remote-Server | – | Fenstertitel „ASCEND – Game Control Suite“, Datenordner `ASCEND` | Logik unverändert; Build ausstehend |
| Eine Instanz pro Sitzung, zweite zeigt die erste | `crates/tray` (`claim`, Mutex, Fensterklasse) | Win32-Mutex + verstecktes Fenster | – | Mutex `Local\ASCEND`, Klasse `AscendTray` (getrennt von Impulse) | Logik unverändert; Laufzeittest ausstehend |
| Spiel über Launcher-Wrapper starten (`--game <exe>`) | `crates/app/src/host.rs`, `shell/page/hosted.rs` | Start nach Hinweisen, Ende mit dem Spiel | – | keine | Logik unverändert |
| Neustart als Administrator (`--launch <id>`) | `app/main.rs`, `shell/run/elevation.rs`, `updater::restart_elevated` | UAC-Neustart, Spiel wird fortgesetzt | DLG (Start) | keine | Logik unverändert |
| Fensterposition merken (mehrere Monitore) | `shell/src/placement.rs` | gespeicherte Bounds + Display-ID | – | keine | Logik unverändert |
| Eigene Titelleiste (Ziehen, Min/Max/Schließen) | `shell/page/header.rs` | `WindowControlArea` | TB | neu gestaltet: Logo, Wortmarke, Navigation mit Namen ab 1200 px | Syntax geprüft (rustfmt); Build ausstehend |
| Log (Puffer, Datei, Ansicht, Filter, Kopieren, Ordner) | `crates/journal`, `shell/log_view.rs` | `ascend.log`/`ascend.old.log` | SL > Log | Dateiname; „Fehler melden“ nur mit ASCEND-Repository | Logik unverändert |
| Absturzabbilder des Spiels | `wand/src/dumps.rs`, `shell/crash.rs` | `dumps\crash`, neueste 3 | – | keine | Logik unverändert |

## 2. Konto, Einrichtung, Anmeldung

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Ersteinrichtung „Bevor es losgeht“ (Zustimmung) | `shell/page/disclaimer.rs` | Dialog, nichts erreicht das Konto vor „Ich stimme zu“ | DLG | Texte: „ASCEND“ statt „Impulse“ | Logik unverändert |
| Komponenten: Wand-Trainerdateien, WebView2 (Fehlend/Herunterladen/Fortschritt) | `shell/setup`, `shell/page/setup_notice.rs`, `wand/src/install.rs`, `wand/src/files` | Squirrel-Feed, Signaturprüfung `PUBLISHERS` | DLG, ES > App > Komponenten | Texte | Logik unverändert |
| Anmeldung (Wand-Formular, Turnstile, DPAPI) | `wand/src/session`, `wand/src/browser.rs`, `shell/page/signed_out.rs` | Login/Passwort nur an Wand | DLG, TB („Nicht angemeldet“) | Texte | Logik unverändert |
| Konto-Name in der Titelleiste | `shell/account.rs`, `page/header.rs` | Name neben Einstellungen | TB | bleibt neben „Einstellungen“ | Build ausstehend |
| Wand parallel geöffnet: warten / Wand schließen | `wand` `Plan::rival`, `shell/run` | Lauf wartet | SP | keine | Logik unverändert |

## 3. Spielebibliothek und Spieleerkennung

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Installierte Spiele: Steam, Epic, GOG, Ubisoft, Xbox/Game Pass, Rockstar, EA, eigenständige | `crates/launchers/*` | Launcher-Daten lesen | BIB | keine | Logik unverändert |
| Spiel manuell hinzufügen (EXE) | `shell/library/picker.rs`, `launchers/custom.rs` | Dateiauswahl | BIB, Suche | keine | Logik unverändert |
| Suche über alle Trainer (Strg+K) | `shell/library/picker.rs`, `page/header.rs` `search_box` | Picker | TB | Look aus dem Theme | Logik unverändert |
| Spieleliste: Breite ziehen, Leiste mit Vorschaubildern, ausblenden | `shell/library/sidebar.rs` | gespeicherte Breite | BIB | Look aus dem Theme | Logik unverändert |
| Quellenmenü, Favoriten- und Live-Markierungen | `shell/library/source_menu.rs`, `Marks` | | BIB | keine | Logik unverändert |
| Spielkatalog, Cache, Bilder | `wand/src/catalog`, `client::media`, `shell/ui/art.rs` | lokal zuerst | BIB, SP | keine | Logik unverändert |

## 4. Trainer

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Start mit Trainer / Verbinden mit laufendem Spiel | `client/run`, `shell/run/*`, `crates/agent` | Prozess finden/starten, Trainer laden | SP (Banner) | Look aus dem Theme | Logik unverändert |
| Trainer-Sheet: Schalter, Schieberegler, Zahl, Auswahl, Aktion | `shell/cheats/controls.rs`, `cheats/list.rs`, `trainer/*` | | SP | Look aus dem Theme | Logik unverändert |
| Favoriten (angeheftete Mods) | `shell/trainer`, `page/hero.rs` | `GameProfile.favorite` | SP | keine | Logik unverändert |
| Collections (gespeicherte Wertesätze) | `shell/cheats/collections.rs` | | SP | keine | Logik unverändert |
| Notizen zum Trainer; Aufbereitung der Mod-Liste (Zeilen, Zahlenfelder) | `shell/cheats/notes.rs`, `cheats/printed.rs` | | SP | keine | Logik unverändert |
| Trainer-Version wählen | `wand` `/v3/trainers/<id>`, `shell/trainer/title.rs` | | SP | keine | Logik unverändert |
| Sitzung: Uhr, aktive Mods, Status | `shell/run/clock.rs`, `run/view.rs`, `session_panel` | | SP, SL | keine | Logik unverändert |
| Proxy-Launcher (GameLauncher.exe) | `wand/src/proxy.rs` | einzige Schreibstelle im Spielordner | – | keine | Logik unverändert |

## 5. Hotkeys

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Globale Tastenhaken | `crates/keyhook` | Low-Level-Hook | – | keine | Logik unverändert |
| Belegen, Konflikte, Bereich (nur aktives Spiel), Import | `shell/hotkeys/*` | Popover, Clash-Erkennung | SP, ES > Hotkeys | Look aus dem Theme | Logik unverändert |
| Status Hotkeys an/aus, Belegungsmodus | `page/status.rs` | | SL | keine | Logik unverändert |

## 6. Overlay

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Overlay über dem Spiel (Strg+Umschalt+O) | `shell/overlay/*`, `crates/topmost` | HUD mit Docks | OV | Look aus dem Theme (hell) | Logik unverändert |
| In-Game-Overlay (Wand-DLL im Spielbild) | `wand/src/overlay`, `shell/overlay/in_game.rs` | signierte `overlay_game*.dll` | OV | keine | Logik unverändert |
| Docks: Mods, Karte, Sitzung, Minimap; verschiebbar | `shell/overlay/docks`, `hud/*` | | OV | Look aus dem Theme | Logik unverändert |
| Overlay-Einstellungen, Tasten neu belegen (Zahnrad) | `shell/overlay/settings.rs`, `hud/gear.rs` | | ES > Overlay, OV | keine | Logik unverändert |
| Exklusiv-Vollbild-Warnung, „nicht verfügbar“ (Proton), Aus pro Spiel | `overlay/warning.rs`, `unavailable.rs`, `wine.rs` | | DLG | keine | Logik unverändert |
| Vor Aufnahme verbergen | `crates/topmost/src/window.rs` | Display-Affinity des Fensters | ES > App | keine | Logik unverändert |
| Bildschirmfoto eines Fensters (Pin mit Bild) | `crates/capture` | Windows.Graphics.Capture | KA, OV | keine | Logik unverändert |

## 7. Interaktive Karten

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Karten der Spiele (Kacheln, PMTiles), Ebenen, Kartenstil | `wand/src/map`, `shell/map/stage/*` | | KA, SP (Kartenpanel) | Look aus dem Theme | Logik unverändert |
| Live-Position, Blickrichtung, Folgen | `shell/map/live.rs`, `wm_coord_*` | | KA, OV (Minimap) | keine | Logik unverändert |
| Pins, Gruppen, Kategorien, Icons, Bilder/Clips | `shell/map/board/*`, `map/card/*`, `map/groups/*` | | KA | keine | Logik unverändert |
| Ansichten (Views), Gefunden-Fortschritt | `shell/map/views/*`, `map/sidebar/*` | | KA | keine | Logik unverändert |
| Packs: Export/Import `.impack`, Vergleich | `shell/map/packs/*` | | KA | Dateiendung bleibt `.impack` (Kompatibilität) | Logik unverändert |
| Teleport, Pin hier (mit Bild), Tour | `map/board/teleport.rs`, `map/maps/pin_here.rs`, `help/tours.rs` | | KA, OV | keine | Logik unverändert |
| Import aus Wand (Pins, gefunden) | `map/maps/import.rs`, `AccountMaps` | | KA | keine | Logik unverändert |

## 8. Fernsteuerung (Smartphone)

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Server im LAN, Kopplung per QR-Code, Cookie-Sitzung, WebSocket | `crates/remote`, `shell/remote/*` | Port 8742 ff., `HttpOnly; SameSite=Strict` | TB > Fernsteuerung (DLG) | Cookie-Name `ascend`; Nav-Eintrag mit Namen, grüner Punkt bei aktivem Server | Tests angepasst; Laufzeittest ausstehend |
| Geräte verwalten, widerrufen | `shell/remote/access.rs` | | DLG | keine | Logik unverändert |
| Firewall-Prüfung, Freigabe (UAC), Netzwerk privat | `crates/firewall` | PowerShell `New-NetFirewallRule` | DLG | Regelname „ASCEND remote panel“ | Logik unverändert |
| Smartphone-Oberfläche (Bibliothek, Trainer-Sheet, Steuerelemente, Notizen) | `web/panel/src/*` | Preact + Tailwind | RP | helles ASCEND-Design, Favicon, Titel; Akzent kommt weiter von der App | nicht gebaut (kein npm); Build in CI |

## 9. Plugins, Ressourcen, Sounds, Sprachen

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Plugin-System (WASM-Host, Quellen, Grenzen, Cache) | `crates/plugins`, `crates/sdk`, `shell/plugins/*` | wasmi | ES > Plugins | keine | Logik unverändert |
| Ressourcen und Cache (Größen, Leeren) | `shell/resources/*` | | ES > Ressourcen | keine | Logik unverändert |
| Sounds (Hinweistöne, eigene WAV) | `crates/sound`, `shell/sounds/*` | | ES > Sounds | keine | Logik unverändert |
| 17 Sprachen, Überschreibungen, Export, Abdeckung | `crates/i18n`, `locales/`, `shell/settings/language.rs` | Fluent | ES > App | Deutsch beim ersten Start; „System“ bleibt wählbar | Locale-Sync/Lock offline nachgerechnet (Python-Port) |
| Darstellung: Looks, Akzent, Fläche, Dichte, Text, Radius, Bühne, Bewegung | `shell/settings/appearance.rs`, `look.rs`, tweak-theme | Theme-Datei als Patch | ES > Design | neuer Standard-Look `ascend`; Impulse-Looks bleiben | Build ausstehend |
| Infobereich (Öffnen, Trainer stoppen, Overlay, Beenden), In-Tray schließen | `crates/tray`, `shell/systray.rs` | | TRAY | Tooltip „ASCEND“, ASCEND-Symbol | Logik unverändert |

## 10. Hilfe, Info, Updates

| Originalfunktion | Datei / Modul | Vorhandene Implementierung | ASCEND-Ansicht | Erforderliche UI-Anpassung | Funktionsprüfung |
|---|---|---|---|---|---|
| Hilfe (F1), Touren, Antworten | `shell/help/*` | Tour-Anker | TB > Hilfe | Nav-Eintrag mit Namen | Logik unverändert |
| Info-Tab (Version, Links, Kontakt) | `shell/about/*` | | ES > Info | ASCEND-Logo und Name; Herkunft Impulse; Bug-Link nur mit ASCEND-Repository | Tests angepasst; Build ausstehend |
| Update-Prüfung, Download mit SHA-256, Tausch beim Beenden, Kanal stabil/Vorab, Überspringen, Changelog | `crates/updater`, `shell/update/*` | GitHub-Release-Feed | ES > Info, SL, DLG | eigener Feed (`ASCEND_REPO`), Assets `ASCEND.*`, Zustand „kein Update-Kanal“ | Tests angepasst; Build ausstehend |

## 11. Seitenstruktur von ASCEND

Impulse hat **eine Hauptseite** (Titelleiste, Spieleliste, Spielbereich, Statusleiste) und öffnet alles Weitere als Dialog oder Ebene. ASCEND behält diese Struktur, damit keine Funktion unerreichbar wird, und ordnet die Ziele der Titelleiste als horizontale Navigation an:

| Navigation (TB) | Ziel | Original-Element |
|---|---|---|
| Suche | Spielesuche (Strg+K) | Suchfeld |
| Fernsteuerung | Dialog REMOTE PANEL | Telefon-Symbol |
| Hilfe | Hilfe und Touren (F1) | `?`-Symbol |
| Einstellungen | Dialog mit den Tabs Design, Overlay, Hotkeys, Sounds, App, Ressourcen, Plugins, Info | Zahnrad |

Weitere Ansichten (alle unverändert erreichbar): Spiel-Detailansicht mit Trainer (Klick in der Spieleliste), Karte (Kartenpanel > Vollbild), Overlay (Hotkey), Log (Statusleiste), Changelog (Version in der Statusleiste), Ersteinrichtung, Anmeldung, Komponenten, Update-Dialog, Administrator-Abfrage, Kontextmenüs der Karte und der Spieleliste.

## 12. Abgleich mit den Designentwürfen

**Die Designbilder (Master-Referenz „Control Center“ und Unterseiten) lagen dieser Lieferung nicht bei.** Ein Element-für-Element-Abgleich ist deshalb noch offen. Die Regeln, nach denen er erfolgt, und die Bereiche, die laut Auftrag (Abschnitt 4) nicht im Original vorkommen und darum aus jedem Entwurf zu entfernen wären:

| Mögliches Entwurfselement | Im Impulse-Quellcode? | Behandlung |
|---|---|---|
| Horizontale Hauptnavigation | als Titelleisten-Symbole | übernommen, Einträge = vorhandene Ziele (Tabelle 11) |
| Bibliothek, Spielkarten, Spieldetails, Trainer-Mods | ja | übernommen |
| Favoriten, Collections, Hotkeys, Overlay, Karte, Minimap, Fernsteuerung | ja | übernommen |
| Dashboard-Kacheln mit Statistiken (Spielzeit gesamt, Anzahl Trainer, Erfolge) | nein (nur Sitzungsuhr und Zähler aktiver Mods) | entfernen |
| Hardware-Monitoring (FPS, CPU, GPU, Temperatur) | nein | entfernen |
| Cloud-Sync, Backups, Konten außer Wand | nein | entfernen |
| Premium/Abo, Lizenzanzeige, Upgrade-Schaltflächen | nein | entfernen |
| Mod-Manager, zusätzliche Trainer-Quellen, Controller-Profile, Automationen | nein (Plugins sind die einzige Erweiterung) | entfernen |
| Neuigkeiten-/News-Feed | nein (nur Changelog) | entfernen oder durch Changelog ersetzen |
| Beispielspiele, -cover, -zahlen | – | nie übernommen: nur echte Programmdaten |

Sobald die Bilder vorliegen, wird diese Tabelle durch die konkrete Liste der Bedienelemente je Entwurf ersetzt.
