# Sicherheitsprüfung (getrennt vom Redesign)

Geprüft wurden alle Stellen, die ASCEND gegenüber Impulse `68be616` ändert, und die Mechanismen, die diese Änderungen berühren. Keine vorhandene Sicherheitsvorkehrung wurde entfernt oder abgeschwächt; Windows Defender, SmartScreen und die Firewall bleiben unberührt.

## Ergebnisse zu den ASCEND-Änderungen

| Thema | Befund | Maßnahme |
|---|---|---|
| Update-Quelle | Der Updater vertraut dem Feed als Herausgeber: Der SHA-256-Digest steht im selben Feed wie die Datei. Ein Platzhalter-Repository (z. B. ein erfundener Name) könnte von Dritten registriert werden und dann „Updates“ ausliefern. | Kein Platzhalter. Das Repository kommt nur aus `ASCEND_REPO` beim Build, wird auf `owner/name` mit GitHub-Zeichen geprüft; ohne Wert fragt ASCEND niemanden. |
| Verwechslung mit Impulse-Releases | Impulse-Releases tragen `Impulse.exe`/`Impulse.zip`. | ASCEND akzeptiert nur `ASCEND.exe`/`ASCEND.zip` und im ZIP nur den Eintrag `ASCEND.exe` (groß/klein genau). |
| Getrennte Kennungen | Gleicher Mutex/gleiche Fensterklasse hätte ein laufendes Impulse statt ASCEND „geweckt“ und den Update-Neustart vermischt. | `Local\ASCEND`, `AscendTray`, eigener Datenordner, eigene Firewall-Regel, eigener Cookie-Name. |
| Fehlerberichte | Ohne eigenes Repository wären Berichte (mit Version, ggf. Log) bei Impulse gelandet. | Fehlerbericht nur mit `ASCEND_REPO`. |
| Linux-Skript | `curl … | sh` lädt Skript und EXE aus `ASCEND_REPO`. Wie bei Impulse ohne Signaturprüfung der EXE. | Unverändert übernommen; `ASCEND_REPO` ist Pflicht beim Installieren, nicht beim Spielstart. Empfehlung unten. |
| Datei-Versionsinfo | `ascend.rc` mit `#pragma code_page(65001)`; nur Texte. | – |
| Theme-Vorgabe, Remote-CSS | reine Darstellung | – |

## Bestehende Mechanismen (unverändert, zur Kenntnis)

- **Fernsteuerung:** HTTP ohne TLS im LAN; Kopplung per QR-Code, Sitzungs-Cookie `HttpOnly; SameSite=Strict`. Die App warnt selbst: „nur vertrauenswürdige Netzwerke“. Die Firewall-Freigabe gilt nur für private und Domänen-Netzwerke.
- **Wand-Dateien:** nur mit gültiger Signatur von WeMod LLC (früher Daring Development Inc.) geladen und bis Laufende gesperrt; ASCEND liefert keine aus.
- **Anmeldedaten:** nur in der Sitzung, unter DPAPI des Benutzers; Tokens, Passwörter und Antworten werden nie geloggt.
- **Plugins:** WASM in `wasmi` mit Grenzen; Netzwerk nur https, nur öffentliche Adressen, nur erlaubte Hosts.
- **Updates:** nur https, Digest vor dem Entpacken, Tausch beim Beenden mit Rückfall auf die alte Datei.

## Empfehlungen (nicht umgesetzt, da neue Funktion bzw. Sache des Herausgebers)

1. `ASCEND.exe` vor dem Release mit einem Code-Signing-Zertifikat signieren (SmartScreen, Vertrauen).
2. Für das Release-Repository Branch- und Tag-Schutz sowie „immutable releases“ aktivieren; das Release-Token auf `contents: write` beschränken (so in `release.yml`).
3. Langfristig: Update-Digests mit einem eigenen Schlüssel signieren, statt dem Feed allein zu vertrauen (Änderung am Updater, daher hier nicht vorgenommen).

## Datenschutz

ASCEND sendet keine Analysedaten (wie Impulse). Netzwerkzugriffe: WeMod-API und -CDN (Konto, Trainer, Karten), GitHub-API des eigenen Repositorys (nur mit `ASCEND_REPO` und eingeschalteter Update-Prüfung), Microsoft (WebView2-Download auf Knopfdruck). Die Links zu Discord, Buy Me a Coffee und der E-Mail des Impulse-Autors öffnen sich nur auf Klick.
