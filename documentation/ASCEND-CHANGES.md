# Änderungen gegenüber Impulse

Ausgangsstand: Impulse `68be6167b7f2ee3ef7746f6ea4aff15ae23f6005`, tweak-ui `e7c27f94564b8b4863dffe669a1664b528f6211e`. Datum der Änderungen: 2026-12-07. Vollständig nachvollziehbar mit `git diff 68be616` in diesem Repository und dem Patch unter `patches/tweak-ui/`.

Grundsatz: Keine Geschäftslogik geändert, keine Funktion hinzugefügt oder entfernt. Geändert wurden Erscheinungsbild, Namen, Kennungen, die ASCEND von Impulse trennen, und die Update-Quelle.

## 1. Designsystem (Theme)

| Datei | Änderung | Grund |
|---|---|---|
| tweak-ui `theme/presets/ascend.json` (Patch) | neue Vorgabe `ascend`: hell, Akzent `#7094C4`, Glas, weiche Formen, Radius 14, Systemschrift, reduzierte Bewegung, Farben für Seite, Text, Erfolg, Warnung, Fehler | zentrale Definition aller Farben, Abstände, Rundungen, Schatten (siehe [DESIGNSYSTEM.md](DESIGNSYSTEM.md)) |
| tweak-ui `theme/src/file.rs` (Patch) | `ascend` in `PRESETS`; Test für die Vorgabe | Vorgaben werden nur aus dieser Liste gelesen |
| `crates/shell/src/settings/look.rs` | `BASE = "ascend"`; ohne gespeicherten Look gilt `ascend` | Standard-Look von ASCEND; die Impulse-Looks `hud`, `oled`, `web` bleiben wählbar |

## 2. Titelleiste und Ansichten

| Datei | Änderung |
|---|---|
| `crates/shell/src/page/header.rs` | ASCEND-Zeichen (Gipfel im Akzent-Kachel), Wortmarke „ASCEND“, ab 1440 px „Game Control Suite“; Fernsteuerung, Hilfe und Einstellungen als horizontale Navigation mit Namen ab 1200 px (darunter nur Symbole, wie bei Impulse, damit die Suche Platz behält); Höhe 56 px; aktiver Remote-Server als grüner Punkt (Status-Farbe statt Akzent). Gleiche Aktionen, gleiche Tour-Anker. |
| `crates/shell/src/about/view.rs` | Kopf mit ASCEND-Zeichen, Name und Zusatz; Fehlerbericht nur, wenn der Build ein ASCEND-Repository kennt |
| `crates/shell/src/page/status.rs` | Version als „ASCEND 1.0.0“; Fehlerbericht-Link wie oben |
| `crates/shell/src/log_view.rs` | Fehlerbericht-Knopf wie oben |
| `crates/shell/assets/icons/logo.svg`, `crates/shell/src/ui/assets.rs` | Symbol `Icon::Logo` |
| `crates/shell/src/page/mod.rs` | `BRAND`, `SUITE` für ABOUT freigegeben |

### Control Center und Navigation (nach der Master-Referenz, 2026-12-08)

| Datei | Änderung |
|---|---|
| `crates/shell/src/page/control/` (neu) | Control Center: Sitzung starten, Karten (Collections & Favoriten, Overlay, Remote, Hotkeys, Updates), Spielbibliothek als Kacheln/Liste. Liest nur die vorhandenen Owner und ruft ihre Befehle auf (`Library::open`, `Ask::launch`, `Trainers::toggle_favorite`, `prefs.remote`, Einstellungen-Tabs). |
| `crates/shell/src/page/nav.rs` (neu) | Navigation Control Center · Bibliothek · Plugins · Einstellungen; `View` der Seite |
| `crates/shell/src/page/mod.rs` | Seite zeigt Control Center oder Bibliothek; `clear` (Touren, Overlay) führt zur Bibliothek |
| `crates/shell/src/page/header.rs` | Titelleiste: voller Name, Statuschip, Symbole für Fernsteuerung und Hilfe, Konto öffnet Einstellungen |
| `crates/shell/src/settings/view.rs` | `Tab` öffentlich, `open_at(tab)` |
| `crates/shell/assets/icons/` | neue Symbole: grid, gamepad, puzzle, wifi, monitor, keyboard, refresh, list, search |
| `locales/*` | Abschnitt „Control center“ (englisch, deutsch; andere Sprachen bis zur Übersetzung englisch) |

### Hinweis beim Schließen in den Infobereich (auf Wunsch, 2026-12-08)

Abweichung vom Grundsatz „keine zusätzlichen Funktionen“, ausdrücklich gewünscht: Schließt das X das Fenster in den Infobereich (Impulse-Einstellung „In den Tray“, Standard), zeigt Windows eine Benachrichtigung „ASCEND läuft weiter“ mit dem Hinweis, wie man es öffnet, beendet oder das Verhalten unter Einstellungen > App ändert.

| Datei | Änderung |
|---|---|
| `crates/tray/src/lib.rs` | `Tray::notify(title, body)`: Benachrichtigung über das vorhandene Infobereich-Symbol (`Shell_NotifyIconW`, `NIF_INFO`) |
| `crates/shell/src/systray.rs` | beim Verbergen durch das X `notify` aufrufen |
| `locales/*` | `tray-hidden`, `tray-hidden-body` (englisch, deutsch) |

## 3. Branding und Eigenständigkeit

| Datei | Vorher | Nachher |
|---|---|---|
| `crates/app/Cargo.toml` | Binary `Impulse` | Binary `ASCEND` → `ASCEND.exe` |
| `Cargo.toml`, `Cargo.lock` | Version 0.9.0 | 1.0.0 (alle Workspace-Crates) |
| `crates/app/assets/ascend.rc` (vorher `impulse.rc`), `build.rs` | nur Symbol | Symbol + `VERSIONINFO` (Produktname, Beschreibung, Version, Copyright-Hinweis auf Impulse/GPL) |
| `crates/app/assets/logo.{ico,png,svg}` | Impulse-Quadrat | ASCEND-Logo (Fenster, Taskleiste, Infobereich nutzen Ressource 1) |
| `crates/app/src/main.rs` | Titel „Impulse“, `%LOCALAPPDATA%\Impulse` | „ASCEND – Game Control Suite“, `%LOCALAPPDATA%\ASCEND` |
| `crates/tray/src/lib.rs` | Mutex `Local\Impulse`, Klasse `ImpulseTray` | `Local\ASCEND`, `AscendTray` |
| `crates/shell/src/systray.rs` | Tooltip „Impulse“ | „ASCEND“ |
| `crates/firewall/src/elevate.rs` | Regel „Impulse remote panel“ | „ASCEND remote panel“ |
| `crates/journal` | `impulse.log`, Kopfzeile „Impulse …“ | `ascend.log`, „ASCEND …“ |
| `crates/remote/src/http.rs` (+ Tests) | Cookie `impulse` | Cookie `ascend` |
| `crates/wand/src/transport/webview.rs` | unsichtbares Brückenfenster „Impulse“ | „ASCEND“ |
| `crates/wand/src/overlay/mod.rs` | Pfad im manuellen (ignorierten) Test | `ASCEND` |
| `crates/fetch/src/lib.rs` | User-Agent `Impulse/<version>` für öffentliche CDNs und GitHub | `ASCEND/<version>` (Anfragen an WeMod tragen weiter den Wand-User-Agent, wie bei Impulse) |
| `crates/shell/src/crash.rs`, `crates/app/src/host.rs`, `crates/wand/src/session/mod.rs` | „Impulse“ in Log- und Fehlertexten | „ASCEND“ |
| `locales/*.ftl`, `locales/en.lock` | „Impulse“ in 38–42 Texten je Sprache | „ASCEND“; ABOUT-Texte nennen Impulse als Grundlage; neue Texte `nav-remote`, `update-state-no-feed`; geänderte ABOUT-Texte in Deutsch übersetzt, in den übrigen Sprachen bis zur Übersetzung englisch |
| `web/panel` | dunkles Design, Titel „Impulse“ | helles ASCEND-Design (`index.css`, Farbklassen), Titel, `theme-color`, Favicon |
| `crates/checks/src/captions.rs` | | „ASCEND“, „ASCEND “, „Game Control Suite“ als Namen zugelassen |
| `scripts/linux/ascend-proton` (vorher `impulse-proton`) | Impulse-Release, `~/.local/share/impulse` | ASCEND-Release aus `ASCEND_REPO`, `~/.local/share/ascend`, Werkzeug „ASCEND“ |
| `scripts/ui.ps1`, `scripts/smoke.ps1` | `Impulse.exe`, `%LOCALAPPDATA%\Impulse` | `ASCEND.exe`, `%LOCALAPPDATA%\ASCEND` |

## 4. Sprache

| Datei | Änderung |
|---|---|
| `crates/shell/src/settings/mod.rs` | Erster Start (keine Zustimmung, keine Sprache gewählt): Sprache Deutsch. „System“ bleibt eine Wahl im Tab App. |

## 5. Updates

| Datei | Änderung |
|---|---|
| `crates/shell/src/about/links.rs` | Repository und Feed: `ASCEND_REPO` (zur Build-Zeit, `owner/name` geprüft); ohne: kein Feed, kein Fehlerbericht. Link „GitHub“ zeigt auf Impulse (Herkunft). E-Mail-Betreff „ASCEND …“. |
| `crates/shell/src/update/mod.rs`, `update/panel.rs`, `ui/key/update.rs` | Zustand `NoFeed`: keine Anfrage, Anzeige „für diesen Build ist kein Update-Kanal eingerichtet“, „Jetzt prüfen“ deaktiviert |
| `crates/updater/src/feed.rs`, `install.rs` (+ Tests) | Assets `ASCEND.exe` / `ASCEND.zip`, ZIP-Eintrag `ASCEND.exe`: ein Impulse-Release ist nie ein ASCEND-Update, selbst bei falschem Feed |

Das manuelle Feld `update_feed` in `settings.json` (vorhanden in Impulse) bleibt unverändert nutzbar.

## 6. Repository und Build

| Datei | Änderung |
|---|---|
| `.github/actions/tweak-ui/action.yml` | tweak-ui am gepinnten Commit, Patches anwenden |
| `.github/workflows/ci.yml` | Panel bauen und prüfen, Release-Build, Artefakt `ASCEND.exe`, Tests, Clippy |
| `.github/workflows/release.yml` | `ASCEND.exe`/`ASCEND.zip`, `ASCEND_REPO` = eigenes Repository; Discord-Post von Impulse entfernt |
| `.github/workflows/pages.yml` | entfernt (Webseite von Impulse, keine Programmfunktion) |
| `.github/ISSUE_TEMPLATE/*`, `.github/SECURITY.md` | ASCEND statt Impulse |
| `README.md` | neu; die README von Impulse liegt unter `documentation/upstream/IMPULSE-README.md` |
| `CHANGELOG.md` | Abschnitt 1.0.0; Impulse-Historie bleibt darunter |
| `CLAUDE.md`, `.claude/rules/i18n.md`, `.claude/rules/platform.md` | neue Namen und Pfade |
| `NOTICE.md`, `documentation/*`, `branding/*`, `patches/*` | neu |

## 7. Bewusst nicht geändert

- Cargo-Paketname `impulse` und Crate-Namen: interne Bezeichner; eine Umbenennung hätte Log-Ziele, Prüfungen und den Crate-Graphen ohne sichtbaren Nutzen verändert.
- Entwickler-Variablen `IMPULSE_BLESS`, `IMPULSE_LOCALE`, `IMPULSE_KNOBS`, `IMPULSE_OVERLAY_PID`; internes Protokoll `impulse://` und JS-Funktionen der WebView2-Brücke; Fenstertitel `impulse-overlay-host-resting` (unsichtbar).
- Dateiendung `.impack` der Kartenpacks: Austausch mit Impulse-Nutzern bleibt möglich.
- Alle Texte der Impulse-Historie in `CHANGELOG.md`.
- Die Website `site/` (Impulse) liegt unverändert bei, wird aber nicht mehr veröffentlicht.
- tweak-uis Web-Paket `web/theme/dist/theme.wasm` wurde nicht neu gebaut (kein wasm32-Ziel offline): ASCEND nutzt es nicht, die Galerie und die Vue-Komponenten von tweak-ui kennen die Vorgabe `ascend` erst nach `pnpm --dir web/theme build` in tweak-ui.
