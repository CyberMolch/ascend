# Build-Anleitung – ASCEND 1.0.0

## Reproduzierbare Quellen

| Repository | Commit | Rolle |
|---|---|---|
| https://github.com/tweak-for-me/impulse | `68be6167b7f2ee3ef7746f6ea4aff15ae23f6005` | Ausgangsstand von ASCEND (dieses Repository) |
| https://github.com/tweak-for-me/tweak-ui | `e7c27f94564b8b4863dffe669a1664b528f6211e` | UI-Kit, Theme, GPUI-Fork; wird per Cargo-Pfad `../tweak-ui` eingebunden |

Alle Änderungen von ASCEND an Impulse stehen zusätzlich als ein Patch in `patches/ascend-vs-impulse-68be616.patch` (`git apply` auf einem frischen Klon von `68be616` ergibt genau diesen Stand). ASCEND ändert tweak-ui an genau einer Stelle: `patches/tweak-ui/0001-ascend-preset.patch` (neue Theme-Vorgabe `ascend`). Der Patch gilt für den oben genannten Commit. `Cargo.lock` ist eingecheckt; gebaut wird mit `--locked`.

## Voraussetzungen (Windows 10/11 x64)

- Rust stable, mindestens die Version, die `gpui-pre-windows` verlangt (tweak-ui pinnt 1.99.1 in seiner `rust-toolchain.toml`; diese Datei gilt nur innerhalb von `tweak-ui/` und stört den ASCEND-Build nicht)
- Visual Studio Build Tools 2022 mit „Desktopentwicklung mit C++“ (MSVC, Linker)
- Windows SDK: `rc.exe` (Ressourcen: Symbol, Versionsinfo) und `fxc.exe` (Shader des Release-Builds) im `PATH` oder vom SDK auffindbar
- Node.js 22.22.2+ (22.x) oder 24.15.0+ (24.x) und pnpm 10 (`corepack enable`)
- Git

Für die Prüfungen zusätzlich: `rustup target add wasm32-unknown-unknown`.

## Verzeichnisstruktur

Beide Repositories liegen nebeneinander, der Name des ASCEND-Ordners ist frei:

```
<arbeitsordner>\
  ascend\      dieses Repository
  tweak-ui\    tweak-for-me/tweak-ui am gepinnten Commit, mit ASCEND-Patch
```

## Schritte

```powershell
cd <arbeitsordner>
git clone <ASCEND-Repository> ascend
git clone https://github.com/tweak-for-me/tweak-ui.git tweak-ui
git -C tweak-ui checkout e7c27f94564b8b4863dffe669a1664b528f6211e
git -C tweak-ui apply ..\ascend\patches\tweak-ui\0001-ascend-preset.patch

cd ascend
# Optional, für Release-Builds: das eigene ASCEND-Repository (owner/name).
# Daraus liest die App ihre Updates und öffnet dort Fehlerberichte. Ohne die Variable meldet
# ASCEND "kein Update-Kanal eingerichtet" und bietet keinen Fehlerbericht an.
$env:ASCEND_REPO = 'meine-organisation/ascend'

.\scripts\panel.ps1              # baut web\panel\dist (Remote-Oberfläche), die cargo einbettet
cargo build --release --locked   # ergibt target\release\ASCEND.exe
```

Debug-Build: `cargo build` (Shader werden zur Laufzeit kompiliert, `fxc.exe` ist nicht nötig).

## Prüfungen

```powershell
.\scripts\check.ps1
```

Das Skript gleicht zuerst `locales/` an `en.ftl` an, prüft dann `cargo fmt`, Clippy mit `-D warnings`, alle Tests und – sofern installiert – `pnpm verify` des Remote-Panels. Bildschirmfotos der Hauptzustände für den Vorher-nachher-Vergleich: `.\scripts\smoke.ps1 ascend` (Ausgabe `target\smoke\ascend\`).

## Build-Pipeline (GitHub Actions)

- `.github/workflows/ci.yml` – bei jedem Push und Pull Request auf `windows-latest`: tweak-ui am gepinnten Commit auschecken und patchen (`.github/actions/tweak-ui`), Remote-Panel bauen und prüfen, `cargo build --release --locked`, `ASCEND.exe` als Artefakt hochladen, Tests, Clippy. Manuell startbar („Run workflow“).
- `.github/workflows/release.yml` – bei einem Tag `v1.0.0` (oder `v1.0.1-pre` für eine Vorabversion): wie oben, dann ein GitHub-Release mit `ASCEND.exe` und `ASCEND.zip`. Der Build setzt `ASCEND_REPO` auf das Repository, in dem der Workflow läuft: die veröffentlichte App sucht ihre Updates genau dort.

Ablauf für das erste Release:

1. Dieses Verzeichnis als eigenes GitHub-Repository veröffentlichen (Standardbranch `main` oder `master`).
2. Prüfen, dass `Cargo.toml` (`version = "1.0.0"`) und der oberste Abschnitt von `CHANGELOG.md` übereinstimmen.
3. `git tag v1.0.0 && git push origin v1.0.0`.

## Was im Build anders heißt als bei Impulse

| | Impulse | ASCEND |
|---|---|---|
| Ausgabedatei | `target\release\Impulse.exe` | `target\release\ASCEND.exe` |
| Ressourcen-Skript | `crates/app/assets/impulse.rc` | `crates/app/assets/ascend.rc` (mit `VERSIONINFO`) |
| Release-Assets | `Impulse.exe`, `Impulse.zip` | `ASCEND.exe`, `ASCEND.zip` |
| Update-Quelle | `tweak-for-me/impulse` | `ASCEND_REPO` zur Build-Zeit, sonst keine |
| Linux-Skript | `scripts/linux/impulse-proton` | `scripts/linux/ascend-proton` |

Interne Bezeichner bleiben, wie sie sind: der Cargo-Paketname des Programms (`impulse`, damit Log-Ziele und Prüfungen gleich bleiben), Entwickler-Variablen wie `IMPULSE_BLESS`, `IMPULSE_LOCALE`, `IMPULSE_KNOBS`, das interne Protokoll `impulse://` der WebView2-Brücke.

## Bekannte Grenzen dieser Lieferung

- Weder ASCEND noch das unveränderte Impulse wurden in der Entwicklungsumgebung kompiliert (Linux, kein Zugriff auf crates.io/npm, kein Windows SDK). Die Pipeline oben ist der vorgesehene erste Build.
- Kein Installer: Impulse hat keinen, ASCEND liefert wie Impulse eine portable `ASCEND.exe` (und `ASCEND.zip`). Startmenü-Einträge legt man bei Bedarf selbst an (siehe [INSTALL.md](INSTALL.md)).
