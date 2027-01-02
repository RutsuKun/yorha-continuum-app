## 3.7.0 (02.01.2027)

### Neue Funktionen

- **Nur Linux:** Abgerundete Fensterecken im Windows-11-Stil (`8px`) für das Hauptfenster bei aktiven clientseitigen Dekorationen hinzugefügt, mit automatischem Fallback auf eckige Ecken, falls nicht unterstützt
- **Nur Linux:** Flatpak-Paketierung und Flathub-Metadaten hinzugefügt

### Fehlerbehebungen

- **Nur Linux:** Auflösung mitgelieferter Nexus-Mods-Ressourcen in `.AppImage`-, `.deb`-, `.rpm`- und `.snap`-Paketen behoben
- **Nur Linux:** Größenänderung und Maximierung des Hauptfensters deaktiviert, um die feste Fenstergröße beizubehalten
- **Nur Linux (Flatpak):** Auswahl des Spielordners über das Desktop-Portal sowie Erkennung von Host-Steam-Installationen behoben

## 3.6.0 (01.01.2027)

### Neue Funktionen

- **Nur Linux:** Paketformate `.rpm` und `.snap` zusätzlich zu `.AppImage`, `.deb` und `.tar.gz` hinzugefügt
- **Nur Linux:** Unterstützung für `XDG_DATA_HOME` zum Speichern der Anwendungsdaten hinzugefügt
- **Nur Linux:** Wayland-Anwendungs-ID und automatische Desktop-Icon-Registrierung für eine korrekte Integration in Taskleiste und Anwendungsmenü eingerichtet
- **Nur Linux:** In-App-Updater für `.deb`- und `.rpm`-Pakete über `pkexec` (mit automatischem Fallback auf das System-Software-Center) und automatischem Neustart nach dem Update hinzugefügt

### Leistungsverbesserungen

- **Linux/macOS (Wine):** Das Wine-App-Datenverzeichnis wird nun per Symlink eingebunden statt bei jedem Start kopiert zu werden, mit einer minimalen Fallback-Kopie für Sandbox-Umgebungen

### Fehlerbehebungen

- **Nur Linux:** Doppelte native Fenstertitelleiste über Client-Side Decorations ausgeblendet und das Ziehen des Fensters über die obere Navigationsleiste ermöglicht
- **Nur Linux:** Benötigte Laufzeitbibliotheken (wie `libxkbcommon-x11`) in `.AppImage`- und `.snap`-Pakete eingebunden sowie Laufzeitabhängigkeiten in `.deb`- und `.rpm`-Paketen deklariert
- **Nur Linux:** Verhindert, dass sich `.desktop`-Einträge von `.AppImage` und `.deb` in Desktop-Menüs gegenseitig überlagern, und Icon-Berechtigungen korrigiert
- **Nur Linux:** Selbst-Updates für `.AppImage` korrigiert, sodass das `.AppImage`-Artefakt statt `.tar.gz` heruntergeladen wird, sowie Dateiberechtigungen in `.tar.gz`-Archiven behoben
- **Nur Linux:** Laufzeitkompatibilität von `.snap`-Paketen auf `core24` durch `mesa-2404`-GPU/Vulkan-Unterstützung, mitgeliefertes `libvulkan.so.1`, Wayland-Socket-Verknüpfung und Bereinigung nicht erreichbarer Host-Vulkan-ICD-Pfade behoben
- **Linux/macOS:** Automatischen Fallback auf eine verschlüsselte `auth-session.enc`-Datei hinzugefügt, wenn der Schlüsselbund des Betriebssystems nicht verfügbar ist

## 3.5.0 (01.01.2027)

### Neue Funktionen

- Wenn **Alle Mods ausführen** aktiviert ist, werden nun alle installierten Mods automatisch auf Updates geprüft und veraltete Mods vor dem Spielstart aktualisiert
- `--show-splash` zu den Spielstart-Argumenten hinzugefügt (einschließlich des manuellen Startbefehls unter **Fehlerbehebung**)

### Fehlerbehebungen

- **Nur Linux:** Wayland-, X11- und font-kit-Unterstützung in GPUI aktiviert, um Fensterdarstellung und Schrift-Rendering unter Linux zu beheben
- **Nur macOS:** Veraltete Synchronisierung von `AppleLanguages` in den Systemeinstellungen beim Ändern der App-Sprache entfernt

## 3.4.0 (30.12.2026)

### Neue Funktionen

- Flüssige UI-Animationen für Seitenübergänge, Karten, Modals, Dropdown-Menüs, Benachrichtigungen und Hover-Effekte hinzugefügt
- Automatische Erkennung der Animations- und Bewegungseinstellungen des Betriebssystems sowie einen manuellen Schalter in den **Einstellungen** hinzugefügt

### Fehlerbehebungen

- **Nur Windows:** Unscharfe Schriftdarstellung durch das Upgrade auf GPUI 0.3.0 mit nativem Windows-ClearType-Subpixel-Rendering behoben

## 3.3.0 (29.12.2026)

### Neue Funktionen

- Periodische Update-Prüfungen im Hintergrund für die Kanäle `stable` und `beta` hinzugefügt, sodass laufende Apps neue Versionen automatisch ohne Neustart erkennen
- Das Update-Modal wird nicht angezeigt, während das Spiel läuft, und erscheint automatisch, sobald das Spiel geschlossen wird

## 3.2.0 (28.12.2026)

### Neue Funktionen

- Der separate Update-Startbildschirm wurde durch ein integriertes Update-Modal in der App ersetzt, das das übersetzte Änderungsprotokoll und den Live-Download-Fortschritt anzeigt
- **Nur macOS:** Updates werden jetzt direkt im Update-Modal in der App mit Sparkle im Hintergrund angezeigt und installiert, wodurch das native Sparkle-Fenster ersetzt wird

### Fehlerbehebungen

- Behoben, dass das Hauptfenster beim Start und nach dem Neustart nach einem Update im Hintergrund geöffnet wurde

## 3.1.1 (28.12.2026)

### Neue Funktionen

- Schaltfläche **Änderungsprotokoll** in den **Einstellungen** hinzugefügt, um Versionshinweise direkt in der App anzuzeigen
- Mehrsprachige Versionshinweise in allen unterstützten App-Sprachen für das **Änderungsprotokoll** in der App, den Update-Bildschirm und Sparkle-Updates unter macOS hinzugefügt
- **Nur macOS:** Die gewählte App-Sprache wird mit macOS synchronisiert, sodass native Dialoge wie der Sparkle Updater deiner gewählten Sprache folgen

## 3.0.4 (28.12.2026)

- **Nur macOS:** Startet Steam automatisch im Hintergrund, wenn das Spiel mit NotProton gestartet wird und Steam noch nicht läuft, sodass Steam nicht mehr manuell vorher geöffnet werden muss
- **Nur macOS:** Eine Benachrichtigung beim Warten auf den Start von Steam vor dem Spielstart hinzugefügt

## 3.0.3 (28.12.2026)

- **Bibliothek** an die erste Position der oberen Navigationsleiste verschoben für schnelleren Zugriff auf installierte Mods
- Die Mod-Reihenfolge in der **Bibliothek** an die Katalogreihenfolge unter **Mods durchsuchen** angeglichen
- Den Zurück-Button auf Mod-Seiten angepasst, sodass zur vorherigen Ansicht (**Bibliothek** oder **Mods durchsuchen**) zurückgekehrt wird
- Ein Problem behoben, bei dem der Standard-App-Hintergrund nach einem Update verschwinden konnte, und die Zuverlässigkeit des Bild-Caches verbessert

## 3.0.0 (26.12.2026)

- Vollständige Neuprogrammierung der App in **Rust** — schnellerer Start, geringerer Speicherverbrauch und eine flüssigere, reaktionsschnellere Oberfläche
- Nahtlose In-Place-Updates ohne Installer-Popups nach dem Upgrade auf 3.0.0
- Neuen Tab **Fehlerbehebung** mit automatischer Diagnose, schnellem Ordnerzugriff und teilbaren Berichten hinzugefügt

## 2.3.9 (10.12.2026)

- Allgemeine Stabilitätsverbesserungen und Fehlerbehebungen

## 2.3.8 (05.12.2026)

- Option „Mit Discord anmelden“ im Kontomenü für die direkte Discord-Anmeldung hinzugefügt
- Symbole und Beschriftungen im Kontomenü aktualisiert, inklusive Benutzername als Fallback, wenn kein Discord-Anzeigename gesetzt ist

## 2.3.7 (03.12.2026)

- Unterstützung für das neue Moderator-Rollenabzeichen und Spieler-Tag in der Navigationsleiste, im Profil-Modal, in der PvP-Bestenliste und in den In-Game-Spielerinfos hinzugefügt
- Rollenabzeichen und Avatar-Indikatoren in der PvP-Bestenliste angezeigt
- Discord-Konto- und Rollensynchronisierung mit Echtzeit-Updates bei Änderungen des Discord-Status verbessert

## 2.3.6 (03.12.2026)

- Neuen Bereich Rangliste mit Bestenliste, Matches und Statistiken inklusive Spielersuche, Filterung und Seitennummerierung hinzugefügt
- Profilverwaltungs-Modal mit Discord-Profilsynchronisierung und verbesserten Benachrichtigungen neu gestaltet
- Modal-Header, Schließen-Buttons und interaktives Styling in der gesamten App für bessere Bedienbarkeit aktualisiert

## 2.3.5 (01.12.2026)

- Controller- und Tastaturnavigation mit flüssigerem Wechsel zwischen Maus und Gamepad verbessert
- Fokushervorhebungen und Kartenrahmen auf den Seiten Durchsuchen und Bibliothek für klarere Auswahl verfeinert
- Oberflächendesign und Layout in Menüs, Modals und Mod-Verwaltungsansichten für bessere Konsistenz und Lesbarkeit aktualisiert
- Allgemeine Stabilitätsverbesserungen und Fehlerbehebungen

## 2.3.4 (30.11.2026)

- Visuelle Themes und eigene Symbole für die Beta- und Development-Release-Kanäle hinzugefügt
- Kompatibilität und Erkennung für Wine- und Proton-Laufzeitumgebungen verbessert
- Allgemeine Stabilitätsverbesserungen und Fehlerbehebungen

## 2.3.3 (27.11.2026)

- Verschiedene kleinere Fehlerbehebungen

## 2.3.2 (27.11.2026)

- Verschiedene kleinere Fehlerbehebungen
