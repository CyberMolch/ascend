# Installationsanleitung – ASCEND 1.0.0

## Windows 10 / 11 (x64)

ASCEND ist wie Impulse eine **portable Anwendung**: eine einzelne `ASCEND.exe`, kein Installer.

1. `ASCEND.exe` (oder `ASCEND.zip`, entpacken) aus dem Release des ASCEND-Repositorys laden und in einen eigenen Ordner legen, z. B. `%LOCALAPPDATA%\Programs\ASCEND\`. Der Ordner muss beschreibbar sein: Updates ersetzen die Datei an Ort und Stelle.
2. `ASCEND.exe` starten. Beim ersten Start:
   - Hinweis „Bevor es losgeht“ lesen und mit **Ich stimme zu** bestätigen.
   - Unter **Fehlend** die Wand-Komponenten und, falls nötig, Microsoft Edge WebView2 Runtime herunterladen (oder den offiziellen Wand-Installer verwenden).
   - Mit dem eigenen Wand-(WeMod-)Konto anmelden.
3. Optional einen Startmenü-Eintrag anlegen: Rechtsklick auf `ASCEND.exe` > **An „Start“ anheften**, oder eine Verknüpfung in `%APPDATA%\Microsoft\Windows\Start Menu\Programs\` ablegen.

Windows SmartScreen kann eine unsignierte, neue `ASCEND.exe` zunächst warnen. ASCEND deaktiviert keine Schutzmechanismen; eine Codesignatur ist Sache des Herausgebers.

## Daten

| Was | Wo |
|---|---|
| Einstellungen, Bibliothek, Hotkeys, Collections, Karten-Pins, Look | `%LOCALAPPDATA%\ASCEND\` |
| Log | `%LOCALAPPDATA%\ASCEND\ascend.log`, `ascend.old.log` |
| Eigene Übersetzungen und Schriften | `%LOCALAPPDATA%\ASCEND\locales\` |
| Absturzabbilder eines Spiels | `%LOCALAPPDATA%\ASCEND\dumps\crash` |

Updates ändern nur die EXE; der Datenordner bleibt. Ein installiertes Impulse nutzt `%LOCALAPPDATA%\Impulse\` und wird von ASCEND nicht gelesen oder verändert.

**Deinstallieren:** ASCEND beenden (auch im Infobereich), die EXE löschen, bei Bedarf `%LOCALAPPDATA%\ASCEND\` löschen. Hat man die Firewall-Freigabe für die Fernsteuerung erteilt, die Regel „ASCEND remote panel“ unter *Windows-Sicherheit > Firewall- & Netzwerkschutz > Erweiterte Einstellungen > Eingehende Regeln* entfernen.

## Updates

Eine veröffentlichte ASCEND-Version kennt ihr eigenes Repository (`ASCEND_REPO` beim Build) und sucht nur dort nach neuen Versionen (**Einstellungen > Info**). Ein selbst gebautes ASCEND ohne `ASCEND_REPO` meldet „für diesen Build ist kein Update-Kanal eingerichtet“. Ein Release von Impulse wird nie als ASCEND-Update installiert.

## Fernsteuerung vom Smartphone

Titelleiste > **Fernsteuerung** > **Handyzugriff** einschalten, QR-Code scannen. Smartphone und PC müssen im selben vertrauenswürdigen Netzwerk sein. Blockiert die Windows-Firewall, bietet der Dialog **In Firewall zulassen** an (Windows fragt nach Administratorrechten).

## Linux (Proton, experimentell)

Wie bei Impulse, mit dem umbenannten Skript `scripts/linux/ascend-proton`. Es braucht das ASCEND-Repository, aus dem es `ASCEND.exe` lädt:

```sh
curl -fsSL https://raw.githubusercontent.com/<owner>/<name>/master/scripts/linux/ascend-proton | ASCEND_REPO=<owner>/<name> sh
```

Danach in Steam **ASCEND** als Kompatibilitätswerkzeug wählen. Die Proton-Version wählt die Startoption `ASCEND_PROTON="Proton 10.0" %command%`. Daten liegen unter `~/.local/share/ascend`. Alles Weitere entspricht dem Linux-Abschnitt in [upstream/IMPULSE-README.md](upstream/IMPULSE-README.md), mit „ASCEND“ statt „Impulse“.
