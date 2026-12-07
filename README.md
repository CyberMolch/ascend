<p align="center">
  <img src="branding/ascend-wordmark.svg" alt="ASCEND – Game Control Suite" width="520">
</p>

# ASCEND – Game Control Suite

ASCEND ist eine native Windows-Anwendung zur Steuerung von Spiele-Trainern: per Hotkey, über ein Overlay im Spiel oder vom Smartphone aus, ohne das Spiel zu verlassen.

ASCEND ist ein **UI/UX-Redesign mit eigenem Branding** des Open-Source-Projekts [Impulse](https://github.com/tweak-for-me/impulse) von kitbyte. Programmkern, Architektur und Funktionsumfang sind die von Impulse 0.9.0, unverändert. ASCEND fügt keine Funktion hinzu und entfernt keine.

> [!IMPORTANT]
> Diese Version wurde in einer Linux-Umgebung ohne Zugriff auf crates.io und ohne Windows SDK erstellt. Sie ist **noch nie kompiliert worden**. Den ersten Build erzeugt die mitgelieferte GitHub-Actions-Pipeline oder ein Windows-PC nach [documentation/BUILD.md](documentation/BUILD.md). Was geprüft wurde und was nicht, steht in [documentation/TESTERGEBNISSE.md](documentation/TESTERGEBNISSE.md).

## Was ASCEND kann

Alles, was Impulse 0.9.0 kann (vollständige Liste: [documentation/FUNKTIONSMATRIX.md](documentation/FUNKTIONSMATRIX.md)):

- **Spielebibliothek** aus Steam, Epic, GOG, Ubisoft, Xbox/Game Pass, Rockstar und EA, eigene Spiele per **Spiel hinzufügen**, Suche über alle Trainer (Strg+K).
- **Trainer** über das eigene Wand-(WeMod-)Konto: **Start mit Trainer**, Mods als Schalter, Schieberegler, Zahlen, Auswahl und Aktionen, Favoriten, Collections (gespeicherte Wertesätze), Notizen.
- **Hotkeys**: importieren, selbst belegen, auf das aktive Spiel beschränken.
- **Overlay** (Strg+Umschalt+O): Mods, Karte, Minimap und Sitzung in verschiebbaren Panels, wahlweise über dem Spiel oder im Spielbild.
- **Interaktive Karten**: Live-Position und Blickrichtung, eigene Pins und Gruppen, Ansichten, Packs (Export/Import), Teleport, wo der Trainer es kann.
- **Fernsteuerung** vom Smartphone im selben vertrauenswürdigen Netzwerk (QR-Code-Kopplung).
- **Plugins** (WASM), Sounds, Sprachen (Deutsch ist beim ersten Start eingestellt), Ressourcen und Cache, Log, Hilfe mit Touren, Infobereich, Selbst-Update.

## Was ASCEND anders macht

- Helles Designsystem in dezentem Stahlblau (`#7094C4`), weiche Glasflächen, großzügige Rundungen; die Looks von Impulse bleiben unter **Einstellungen > Design** wählbar.
- Titelleiste mit ASCEND-Logo und horizontaler Navigation (Fernsteuerung, Hilfe, Einstellungen).
- Eigenes Branding: Name, Fenstertitel, Symbole, `ASCEND.exe`, Datei-Versionsinfo, Smartphone-Oberfläche.
- Eigenständig neben Impulse: eigener Datenordner `%LOCALAPPDATA%\ASCEND`, eigene Einzelinstanz, eigene Firewall-Regel, Updates nur aus dem eigenen ASCEND-Repository.

Alle Änderungen Datei für Datei: [documentation/ASCEND-CHANGES.md](documentation/ASCEND-CHANGES.md).

## Benutzung

1. `ASCEND.exe` starten (Windows 10 oder 11, x64) und den Schritten in der App folgen: Wand-(WeMod-)Komponenten und Anmeldung einrichten. ASCEND liefert keine Wand-Dateien mit.
2. Ein Spiel aus der Bibliothek wählen oder mit **Spiel hinzufügen** dessen EXE angeben, dann **Start mit Trainer**.

Installation, Datenordner und Linux (Proton): [documentation/INSTALL.md](documentation/INSTALL.md).

## Aus dem Quellcode bauen

```powershell
git clone <ASCEND-Repository> ascend
git clone https://github.com/tweak-for-me/tweak-ui.git tweak-ui
git -C tweak-ui checkout e7c27f94564b8b4863dffe669a1664b528f6211e
git -C tweak-ui apply ..\ascend\patches\tweak-ui\0001-ascend-preset.patch
cd ascend
$env:ASCEND_REPO = '<owner>/<name>'   # optional: das eigene Release-Repository für Updates und Fehlerberichte
.\scripts\panel.ps1
cargo build --release --locked
```

Ergebnis: `target\release\ASCEND.exe`. Voraussetzungen und Details: [documentation/BUILD.md](documentation/BUILD.md).

## Lizenz und Herkunft

ASCEND steht wie Impulse unter der [GNU General Public License v3.0](LICENSE). Es baut auf:

- **Impulse** © kitbyte / tweak-for-me, GPL-3.0, Commit `68be6167b7f2ee3ef7746f6ea4aff15ae23f6005`
- **tweak-ui** (Kit, Theme, GPUI-Fork) © tweak-for-me, MIT; `vendor/` unter Apache-2.0, Commit `e7c27f94564b8b4863dffe669a1664b528f6211e` mit dem Patch `patches/tweak-ui/0001-ascend-preset.patch`
- Schriften Chakra Petch, Exo 2, JetBrains Mono unter der SIL Open Font License

Einzelheiten: [NOTICE.md](NOTICE.md). Die ursprüngliche README von Impulse liegt unter [documentation/upstream/IMPULSE-README.md](documentation/upstream/IMPULSE-README.md).

ASCEND ist ein inoffizieller Client für das eigene Wand-(WeMod-)Konto und wird weder von WeMod noch vom Impulse-Autor entwickelt oder unterstützt. Trainer sind für Einzelspieler-Offline-Spiele gedacht; in Online-Spielen können sie zu Sperren führen.
