# Pflichtenheft – VectorLume

| | |
|---|---|
| Bezug | [Lastenheft](Lastenheft.md) vom 24.10.2026 |
| Stand | 23.12.2026, Version 0.21.0 (Phasen 1–3 abgeschlossen bis auf Ruida/Galvo, Phase 4 in Arbeit) |
| Status | privat |

Legende: ✅ umgesetzt und getestet · 🟡 teilweise · ⏳ geplant (spätere Phase)

## 1. Zielbestimmung

### 1.1 Musskriterien (Phase 1, erste nutzbare Version)
Alle Anforderungen mit Priorität **M** aus dem Lastenheft: Projektverwaltung, Import, Zeichnen und Bearbeiten,
Farbebenen mit Linie/Füllen/Bild, GRBL-Steuerung mit Streaming, Rahmen, Job-Ursprung, Vorschau mit Laufzeit,
Wegoptimierung, Bereichsprüfung, Simulator.

### 1.2 Wunschkriterien (Phasen 2–3)
Alle Anforderungen mit Priorität **S**: Knotenbearbeitung, Boolesche Operationen, Offset, Arrays, Bild nachzeichnen,
Materialbibliothek, weitere Steuerungen (Ruida, Marlin, Smoothieware, Galvo), Kamera, Rotary.

### 1.3 Abgrenzung
- Kein Nachbau von Code, Grafiken, Texten oder Markenzeichen fremder Programme (siehe Lastenheft Kap. 3).
- Keine Cloud-Funktionen, keine Telemetrie.
- Keine Steuerung der Laser-Hardware ohne die Sicherheitsmechanismen aus Kapitel 7.

## 2. Produkteinsatz und Umgebung

| Bereich | Festlegung |
|---|---|
| Betriebssystem | Windows 10/11 (64 bit); Linux/macOS technisch möglich (plattformunabhängige Bibliotheken) |
| Grafik | wgpu, unter Windows standardmäßig DirectX 12 (Umgebungsvariable `WGPU_BACKEND` überschreibt) |
| Steuerungen | GRBL 1.1 (z. B. Sculpfun SF-A9), USB-seriell, 115 200 Baud |
| Entwicklung | Rust (Edition 2024, Toolchain ≥ 1.88), Cargo-Workspace, Git/GitHub (privat) |

## 3. Architektur

```
                         ┌───────────────────────────────┐
                         │  app (vectorlume.exe)          │  Oberfläche: egui/eframe
                         │  Arbeitsfläche, Panels, Dialoge│
                         └──┬─────────┬─────────┬────────┘
                            │         │         │
             ┌──────────────▼──┐ ┌────▼─────┐ ┌─▼──────────────┐
             │ vl-io           │ │ vl-cam   │ │ vl-device       │
             │ SVG, DXF, Bilder│ │ Wege,    │ │ GRBL-Protokoll, │
             │ Schrift, Export │ │ G-Code,  │ │ Streaming,      │
             └───────┬─────────┘ │ Zeit     │ │ Simulator       │
                     │           └──┬───┬───┘ └─────────────────┘
                     │              │   │
                     │      ┌───────▼┐  │
                     │      │vl-raster│ │   Dithering, Bildaufbereitung
                     │      └───┬────┘  │
                   ┌─▼──────────▼───────▼─┐
                   │ vl-core               │  Geometrie, Pfade, Ebenen, Dokument, Projektdatei
                   └───────────────────────┘
```

| Crate | Aufgabe | Wichtige Typen/Funktionen |
|---|---|---|
| `vl-core` | Geometrie (Punkt, Rechteck, affine Transformation), Bézierpfade und Abflachen, Ebenen/Laser-Einstellungen, Dokument, Projektformat | `Document`, `Object`, `Shape`, `VectorPath`, `CutSettings`, `save_project` |
| `vl-raster` | Bild auf Gravurraster abtasten (auch gedreht/skaliert), Entrauschen, Schärfen, Helligkeit/Kontrast/Gamma, 8 Dithering-Verfahren + Graustufen | `engrave_image`, `dither_gray` |
| `vl-cam` | Werkzeugwege (Linie, Schraffur mit Winkel/Kreuzschraffur/Overscan, Raster), Reihenfolge (nächster Nachbar, innen vor außen), Zeitschätzung, G-Code, Rahmen, Job-Ursprung | `build_job`, `frame_gcode`, `MachineProfile`, `JobSettings` |
| `vl-device` | Treiber-Thread: GRBL mit Zeichenzähl-Streaming und Echtzeitbefehlen, Marlin/Smoothieware mit Senden und Warten; Statusabfrage, Not-Stopp, Simulator für alle drei | `Device`, `Command`, `Event`, `SimTransport` |
| `vl-io` | Import SVG (inkl. Text), DXF (inkl. Blöcke, Bulges, Splines), PDF/AI, HPGL, Bilder; Schrift → Pfad; SVG-/DXF-Export | `import_file`, `text_to_path`, `export_svg`, `export_dxf` |
| `app` | Oberfläche, Bedienlogik, Rückgängig, Einstellungen | `VectorLumeApp` |
| `vl-testkit` | Nur für Tests, wird nicht ausgeliefert: Robustheitsprüfung von Dateilesern mit verfälschten Beispielen | `check`, `variants` |

Die Oberfläche blockiert nie: Werkzeugwege werden in Hintergrund-Threads berechnet, die Maschinensteuerung läuft in einem
eigenen Treiber-Thread und kommuniziert über Kanäle.

## 4. Funktionen und Umsetzungsstand

### 4.1 Projekt und Dateien
| LF | Funktion | Umsetzung | Stand |
|---|---|---|---|
| LF-01 | Neu/Öffnen/Speichern/Speichern unter | Projektformat `.vlume` (JSON, Bilder als PNG eingebettet), sicheres Speichern über Temp-Datei, Nachfrage bei ungespeicherten Änderungen; **Projektnotizen** (*Ansicht → Projektnotizen*, werden mitgespeichert, wahlweise beim Öffnen angezeigt, sonst Hinweis; nicht Teil von Rückgängig) | ✅ |
| LF-02 | Import SVG/DXF/Bilder | SVG über `usvg` (Einheiten, Transformationen, Text → Pfade, Farbe → Ebene, eingebettete PNG/JPEG/GIF/WebP-Bilder mit Lage), DXF (Linie, Kreis, Bogen, Ellipse, LW-/Polylinie mit Bulge, Spline, Blockreferenzen, Einheiten), PNG/JPG/BMP/GIF/WEBP/TIFF; Drag & Drop; Befehlszeile | ✅ |
| LF-03 | PDF/AI/EPS/HPGL | PDF und PDF-kompatible AI (erste Seite, Formular-XObjekte, Farben → Ebenen; Text/Bilder mit Hinweis übersprungen), HPGL/PLT (PU/PD/PA/PR, CI, AA/AR, Stift → Ebene); EPS (auch mit DOS-Binärkopf) über ein installiertes Ghostscript (Suchpfad, `Programme\gs`, PDF24 oder `VECTORLUME_GHOSTSCRIPT`; wird nur als Programm aufgerufen): Umwandlung in PDF mit Texten als Umrissen, ohne Ghostscript ein klarer Hinweis | ✅ |
| LF-03a | Leiterplatten | **Gerber RS-274X** (`.gbr`, `.gtl`, `.gbl`, `.gts`, `.gto` u. a.): Formatangabe (führende/nachfolgende Nullen, absolut/inkrementell), mm/Zoll, Standardblenden C/R/O/P mit Loch, **Blendenmakros** (Primitive 1, 2/20, 21, 22, 4, 5, 7, Variablen und Rechenausdrücke, Belichtung aus = abziehen), Linien und Bögen (G01/G02/G03, Einzel- und Mehrquadrant, Vollkreis), Regionen G36/G37, Polarität dunkel/löschen; alles zu gefüllten Flächen vereinigt (runde Bahnen mit runden Enden, eckige Blenden als Hülle); **Platinenumriss** (Attribut `TF.FileFunction,Profile` oder `.gko`/`.gm1`/`.gml`) als Mittellinie zum Schneiden. **Excellon** (`.drl`, `.xln`): Werkzeuge, metrisch/Zoll, LZ/TZ und Stellenformat (auch KiCads `FILE_FORMAT`), Bohrungen als Kreise, Langlöcher per G85 oder Fräsweg (M15/M16) als Langloch-Umriss, ein Pfad je Werkzeug. Y wird gespiegelt; die erste Datei eines Boards kommt mit 10 mm Rand in die Ecke der Arbeitsfläche, weitere Lagen werden genauso verschoben und bleiben deckungsgleich | ✅ |
| LF-04 | LightBurn-Projekte lesen | `.lbrn2` über „Öffnen“ oder Ziehen auf das Fenster: Ebenen (Modus Linie/Füllen/Versatz-Füllen/Bild, Geschwindigkeit mm/s → mm/min, Leistung max./min., Durchgänge, Zeilenabstand/dpi, Winkel, Füllreihenfolge, Kreuzschraffur, bidirektional, Luft, Ausgabe, ausgeblendet, eigener Name, Priorität → Reihenfolge, Dithering), Rechteck mit Eckenradius, Ellipse, Pfade (Linien und Bézier, gemeinsame Punktlisten), Gruppen (auch verschachtelt, mit Transformation), Texte über die mitgespeicherten Umrisse, eingebettete Bilder samt Kopien und Helligkeit/Kontrast/Gamma, Leistung je Objekt, Projektnotizen samt „beim Öffnen anzeigen“; Werkzeugebenen T1/T2 auf freie Ebenen ohne Ausgabe; getrennte Bild-Einstellungen einer Ebene auf eigene Ebene; Y nach oben → Y nach unten über die Betthöhe. Ergebnis ist ein neues, ungespeichertes Projekt; nicht Übernommenes wird gemeldet. Mit 19 echten Projekten geprüft. Älteres `.lbrn` ⏳ | 🟡 |
| LF-04a | 3D-Modelle als Tiefenbild | STL (binär und ASCII, erkannt an der Länge statt am Kopf „solid“) und OBJ (Vielecke als Fächer, `v/vt/vn`, negative Indizes) über *Importieren* oder Ziehen auf das Fenster; Dialog mit Ansicht (oben/unten/vorne/hinten/links/rechts), Breite (Höhe folgt), Auflösung in px/mm (höchstens 8000 Pixel Kantenlänge und 25 Mio. Pixel), Invertieren und Vorschau; je Pixel die dem Betrachter nächste Oberfläche (Z-Puffer, baryzentrische Interpolation), höchste Stelle weiß, tiefste schwarz, außerhalb weiß; eine bisher leere Ebene graviert das Bild in Graustufen | ✅ |
| LF-04b | xTool-Projekte lesen | xTool Creative Space (`.xcs`, JSON) und xTool Studio (`.xs`, ZIP-Archiv; eigener ZIP-Leser mit Größengrenze je Eintrag und gesamt, CRC-Prüfung, ZIP64/verschlüsselte Einträge abgelehnt) über „Öffnen“, „Öffnen mit“ oder Ziehen auf das Fenster: Pfade, Rechtecke mit Eckenradius, Kreise/Ellipsen, Texte über die mitgespeicherten Schriftzeichen (Zeichen-/Zeilenabstand, Ausrichtung), Bilder (eingebettet oder aus dem Archiv) – jeweils mit Lage, Drehung, Scherung und Spiegelung –, Gruppen und Stapelreihenfolge; Bearbeitungsart je Objekt (Schneiden, Gravieren, Füllen, Bild) → eine Ebene je xTool-Ebene und Art (Name „Art + xTool-Ebene“, „nicht bearbeiten“ → ohne Ausgabe, Ausgeblendetes bleibt ausgeblendet), Reihenfolge Bild, Füllen, Gravieren, Schneiden zuletzt; weitere Zeichenflächen nebeneinander rechts daneben (Hinweis). **Leistung und Geschwindigkeit werden bewusst nicht übernommen** (jeder Laser braucht eigene Werte): alle Ebenen erhalten die Standardwerte, und ein Hinweisfenster nennt die Ebenen, die vor dem Lasern einzustellen sind. Lage und Größe werden mit den in der Datei gespeicherten Maßen verglichen, Abweichungen über 0,05 mm gemeldet; mit 11 echten Dateien geprüft (97 Objekte, Abweichung höchstens 0,02 mm). Ergebnis ist ein neues, ungespeichertes Projekt; nicht Übernommenes (Bildfilter, Masken, Drehachsen-Modus, unbekannte Objektarten) wird gemeldet | ✅ |
| LF-05 | Export | G-Code, SVG (Bilder als PNG eingebettet mit Lage, Bildanpassung und Zuschnitt als `clipPath` – z. B. als Druckvorlage), DXF (R12, Ebenen mit ACI-Farben), **PDF** (eine Seite 1:1 = Entwurf der sichtbaren Ebenen plus 5 mm Rand, zum Drucken in 100 %; Linien-Ebenen als Konturen, Füll-/Bild-Ebenen als Flächen in der Ebenenfarbe, Bilder mit Bildanpassung und Zuschnitt; mit dem eigenen PDF-Import auf Lage und Maß geprüft) | ✅ |
| LF-06 | Rückgängig, Zwischenablage | 200 Schritte; **Bearbeitungsverlauf** (*Bearbeiten → Bearbeitungsverlauf…*: jeder Stand mit seiner Änderung – hinzugefügt, gelöscht, verschoben, skaliert/gedreht, Ebene, Gruppierung, bearbeitet, Reihenfolge, Ebeneneinstellungen; bei einem Objekt mit Namen, sonst mit Anzahl; ermittelt durch Vergleich der Stände über die Objekt-IDs; Klick springt zurück oder vor), Ausschneiden/Kopieren/Einfügen (jedes Mal 5 mm weiter versetzt)/**An Ort und Stelle einfügen** (Strg+Umschalt+V)/Duplizieren | ✅ |
| LF-06a | Tastenkürzel anpassen | *Bearbeiten → Tastenkürzel…*: alle 47 Befehle (Datei, Bearbeiten, Anordnen, Ansicht, Werkzeuge) mit ihrer Belegung, Suche nach Befehl oder Taste; „Ändern“ nimmt die nächste Tastenkombination auf (Esc bricht ab), „Entfernen“ und „Standard“ je Befehl, „Alle auf Standard zurücksetzen“. Auch Befehle ohne Standardkürzel belegbar (z. B. Spiegeln, 90° drehen, Zerlegen, Verschweißen, Zentrieren, Vieleck/Stern/Trimmen/Laschen). Eine schon vergebene Kombination wird beim bisherigen Befehl entfernt und gemeldet; Pfeiltasten, Esc, Eingabe, Leertaste und Tab bleiben fest. Gespeichert werden nur Abweichungen (sprachunabhängig, z. B. `Ctrl+Shift+S`); Menüs und Knopf-Hinweise zeigen die aktuelle Belegung | ✅ |
| LF-07 | Zuletzt geöffnet, Autosicherung | Liste der letzten 10 Dateien; Autosicherung alle 90 s im Hintergrund, Wiederherstellen nach Absturz (die Sicherung wird beim Start beiseitegelegt, damit eine per „Öffnen mit …“ übergebene Datei sie nicht ersetzt); **Fehlerbericht**: ein Programmfehler (Panic) hängt Version, System, Thread, Meldung, Programmstelle und Aufrufliste an `crash.log` im Einstellungsordner an; beim nächsten Start (nach dem Wiederherstellen-Hinweis) erscheint ein Hinweis mit „Bericht öffnen“, ein Fehler in einem Hintergrund-Thread wird sofort gemeldet | ✅ |
| LF-07a | Beschädigte Dateien | Kein Import und kein Öffnen darf abstürzen oder hängen: unlesbare Dateien ergeben eine Meldung. SVG mit Zahlen über 10¹⁵ wird als beschädigt abgelehnt (usvg bräuchte sonst Minuten), DXF-Blockverweise ergeben höchstens 500 000 Elemente (Hinweis), Bögen höchstens eine volle Umdrehung, NaN/∞ in LightBurn-Dateien gelten als fehlend, xTool-Archive höchstens 256 MiB je Eintrag und 1 GiB insgesamt, xTool-Koordinaten über 10⁷ gelten als beschädigt. Ebenenwerte aus Projekten, Materialbibliotheken und LightBurn-Dateien werden auf großzügige sinnvolle Bereiche begrenzt (z. B. 1–1000 Durchgänge, Linienabstand ab 0,001 mm, Leistung 0–100 %), Flächenberechnungen übergehen Konturen mit NaN/∞ oder über 1000 km, und ein Auftrag mit Objekten jenseits von 100 m wird mit Objektnamen abgelehnt | ✅ |

### 4.2 Gestalten und Bearbeiten
| LF | Funktion | Umsetzung | Stand |
|---|---|---|---|
| LF-10 | Arbeitsfläche | Bett mit adaptivem Raster, Lineale in Maschinenkoordinaten (Raster und Lineal auf runden Maschinenwerten, auch bei gespiegelter Achse; Zoll in Vierteln unterteilt), Zoom am Mauszeiger, Verschieben (Mitte/Leertaste); Messwerkzeug (M): Strecke mit Objektfang ziehen, Abstand, ΔX/ΔY und Winkel auf der Arbeitsfläche und in der Werkzeugleiste | ✅ |
| LF-10a | Seitenleiste ausblenden | *Ansicht → Seitenleiste* (auch per Tastenkürzel belegbar) blendet die rechte Leiste mit Ebenen, Laser, Konsole und Bibliothek aus, damit auf kleinen Bildschirmen mehr Arbeitsfläche bleibt; wird gespeichert | ✅ |
| LF-11 | Auswählen und Transformieren | Klick (getroffene Linie vor Fläche; bei Flächen gewinnt das kleinste Objekt, Bilder und Texte mit ihrem Rahmen – Schrift in einer darüberliegenden Vorlage bleibt anklickbar), Umschalt-Klick, Rahmenauswahl (links→rechts: vollständig, rechts→links: berührend), Verschieben, 8 Griffe zum Skalieren, Drehgriff (Umschalt = 15°); Auswahl umkehren, alles auf der aktuellen Ebene, offene Formen auswählen; **Reihenfolge** (*Anordnen → Reihenfolge*, Bild↑/Bild↓, mit Strg ganz nach vorne/hinten): bestimmt die Zeichenreihenfolge und ohne Optimierung die Schnittreihenfolge, mehrere gewählte Objekte wandern als Block | ✅ |
| LF-12 | Zahleneingabe | X/Y/B/H in Maschinenkoordinaten auf 0,001 mm, Seitenverhältnis sperren, Drehen um Winkel; **keine Änderung durch bloßes Anklicken** (egui schreibt beim Verlassen eines Feldes den gerundeten Anzeigetext zurück – Abweichungen innerhalb der Anzeigegenauigkeit gelten nicht als Eingabe, sonst wurde ein 3,8 mm breites Teil z. B. auf 3,800004 mm skaliert; `units::len_changed`, getestet); **Einheit mm oder Zoll** (*Ansicht → Einheit*, beim ersten Start Zoll bei US-Systemsprache): Eingabefelder, Geschwindigkeiten (in/min), Lineale, Raster, Statusleiste, Messwerkzeug, Schrittweiten beim Verfahren und Meldungen rechnen um; Eingabe auch mit Einheit („10 mm“, „2 cm“, „1/4"“, „1 1/2 in“, Komma oder Punkt); intern, in Projektdateien und im G-Code bleibt alles in mm | ✅ |
| LF-13 | Grundformen | Rechteck mit Eckenradius, Ellipse/Kreis, Linie (Umschalt = 45°), Vieleck, Stern; **Formeigenschaften**: Eckenradius (in Dokument-mm; Skalierung und Drehung wandern in die Rechteckmaße, damit die Ecken rund bleiben), Ecken des Vielecks, Zacken und Innenradius des Sterns lassen sich nach dem Zeichnen in der oberen Leiste ändern – auch bei aus LightBurn importierten Rechtecken; die Parameter gelten, solange der Pfad unverändert aus ihnen besteht (Knotenbearbeitung o. ä. macht einen gewöhnlichen Pfad daraus) | ✅ |
| LF-14 | Text | Installierte Schriften und eingebaute **Einlinienschriften** (Hershey Sans/Serif/Script/Cursive/Gothic aus offenen Strichen zum schnellen Gravieren oder Ritzen, fette und kursive Schnitte bzw. Neigung, Umlaute aus Grundbuchstabe und i-Punkt, ß → ss; Danksagung in Lizenzliste und Info), fett/kursiv, Höhe, Zeichen-/Zeilenabstand, **Breite in %** (stauchen/dehnen), **Großbuchstaben** (Eingabe bleibt erhalten), Ausrichtung, Kerning; Text bleibt bearbeitbar (Doppelklick); Text auf Pfad (Versatz, Abstand, Seite); variabler Text mit `{n}` (zählt nach jedem fertigen Job weiter), `{datum}`, `{zeit}`, `{jahr}`; Datenliste aus CSV (Spalten als Platzhalter, `{zeile}`, nächste Zeile nach jedem fertigen Job; `,` `;` Tab, UTF-8/Windows-1252); Umwandeln in Kurven; **Verschweißen** überlappender Buchstaben (Nicht-Null-Regel der Schrift, Löcher bleiben) | ✅ |
| LF-15 | Spiegeln, Drehen, Ausrichten, Verteilen | inkl. **Andocken** (*Anordnen → Andocken*: Auswahl nach links/rechts/oben/unten schieben, bis ihre Kontur – nicht nur die Umrandung – eine andere sichtbare Form berührt, sonst bis an den Rand der Arbeitsfläche; wahlweise mit Abstand), **An Linie spiegeln** (Achse mit dem Messwerkzeug ziehen, Auswahl spiegeln oder gespiegelte Kopie anlegen), „Auf Arbeitsfläche zentrieren“, **An Arbeitsfläche schieben** (3 × 3 Positionen: Ecken, Kantenmitten, Mitte), gleiche Breite/Höhe (Maß der zuerst gewählten Form), Gruppen werden als Einheit behandelt | ✅ |
| LF-16 | Gruppen, Zerlegen, Ausblenden | Gruppieren/Lösen (unabhängig von Ebenen: eine Gruppe darf Objekte verschiedener Ebenen enthalten, jedes behält seine Ebene; „Lösen“ auf einem Pfad aus mehreren Formen erklärt *Zerlegen*), **Automatisch gruppieren** (Auswahl oder alle: jede äußerste Form mit allem, was in einer ihrer geschlossenen Konturen liegt – z. B. Teil mit Löchern nach DXF-Import, damit das Verschachteln es zusammenhält; bestehende Gruppen zählen als Einheit), Zerlegen (ein Objekt je Teilpfad, auch Texte), Gummiband-Umriss (konvexe Hülle der Auswahl als neue Form), Ebenen ausblenden und sperren | ✅ |
| LF-17 | Knotenbearbeitung | Knotenwerkzeug (N): Knoten/Kurvengriffe ziehen, Doppelklick fügt ein, Entf löscht, Segment → Linie/Kurve, Pfad öffnen/schließen; **Auftrennen** am Knoten (geschlossene Form dort öffnen, offene teilen), **Glätten** (beide Griffe auf eine Gerade parallel zu den Nachbarknoten, Linien werden Kurven), **Verlängern** eines offenen Endes entlang der Tangente bis zur nächsten sichtbaren Linie (gerades Ende wird länger, an Kurven wird eine Linie angehängt); Werkzeugleiste mit Symbolen und Tooltips, Kontextmenü mit Text; **Trimmen** (Schere): Klick entfernt das Linienstück bis zu den nächsten Schnittpunkten mit allem Sichtbaren, auch anderen Teilen desselben Objekts und sich selbst; rote Vorschau unter dem Mauszeiger, ohne Schnittpunkt fällt der ganze Teilpfad weg, übrige Teilpfade behalten ihre Kurven, leere Objekte werden gelöscht | ✅ |
| LF-18 | Boolesche Operationen | Vereinigen, Differenz, Schnittmenge, Exklusiv-Oder, Verschweißen (i_overlay); **Zerschneiden**: die oberste Form schneidet die übrigen wie ein Ausstecher – Flächen zerfallen in Inseln innen und außen, offene Linien werden an den Schnittpunkten getrennt, jedes Teil wird ein eigenes Objekt, Ungeschnittenes bleibt unverändert | ✅ |
| LF-19 | Versatz | nach außen/innen/beidseitig (offene Pfade nur einmal umrandet), Ecken rund/spitz/abgeschrägt, offene Pfade werden umrandet | ✅ |
| LF-20 | Reihen-Kopien | Raster, Kreis, entlang eines Pfades (gleichmäßig, an der Richtung ausgerichtet) | ✅ |
| LF-21 | Bild nachzeichnen | Schwellwert, Invertieren, Fleckenfilter, Vereinfachen, Glätten mit Eckenerkennung, Live-Vorschau (eigener Algorithmus). **Umrisse mit Unterpixel-Genauigkeit:** Marching Squares auf den Grauwerten (Abtastpunkte = Pixelmitten, Schwelle zwischen zwei Grauwerten, Lage auf jeder Kante linear eingerechnet, Sattelpunkte nach dem Mittelwert) – bei weichen Kanten folgt die Kontur dem Grauverlauf statt der Pixeltreppe (Test: kantengeglätteter Kreis auf 0,12 px genau), bei harten Schwarzweiß-Bildern die Mitten der Pixelkanten. **Kurvenanpassung** (`vl_core::fit`): Punkte gleichmäßig verdichten, Ecken als örtliche Maxima des Richtungswechsels über eine Messweite suchen, dazwischen Taubin-Glättung (schrumpft nicht; Stärke = Glätten² · 30 Durchgänge), dann kubische Bézierkurven nach Schneider mit Fehlerschranke (Vereinfachen) und Prüfung zwischen den Punkten gegen Überschwinger; glatte Übergänge außer an Ecken, fast gerade Kurven werden Linien; Glätten 0 = Vieleck. Dünne Formen (Dicke 2·Fläche/Umfang) bekommen engere Toleranz und Messweite. **Übernehmen:** jede Kontur ein eigenes Objekt, je Teil des Bildes eine Gruppe (z. B. Kühlschrankmagnete, Aufkleber – sofort einzeln anzuordnen), einzelne Formen bleiben einzeln; *Gruppierung lösen* führt bis auf einzelne Konturen. **Teile erkennen** (`vl_raster::parts`): Lücken bis ~2 px schließen und Eingeschlossenes füllen, Tiefe jedes Flächenpixels, Fluten von innen nach außen – zwei Bereiche vereinigen sich nur, wenn ihre Engstelle mindestens 0,4 × so tief ist wie der flachere (so bleiben sich fast berührende Aufkleber getrennt, Hals und Taille eines Teils nicht); ein Teil braucht einen Kern (Tiefe ≥ Bilddiagonale/150, 4…40 px), flache Stücke ohne Kern (Schneidlinie mit Lücken) gehören zum nächsten Teil in dieser Reichweite; je Kontur entscheidet die Mehrheit ihrer Punkte, eine Kontur, die ein anderes Teil zu mehr als der Hälfte umschließt, gehört zu diesem (Schneidlinie, die den Nachbarn berührt). Testbild: 1622 Konturen, 10 Tiere mit Schneidlinien je eine Gruppe, keine Kontur falsch zugeordnet, 0,2 s. Ergebnis am Testbild: halb so viele Segmente, Augen und Ringe als saubere Ellipsen; Fleckenfilter Standard 2 px²; Konturen mit fast vollständiger Kehrtwende (Spitzen dünner Striche) werden ohne Gehrungsnadeln gezeichnet (geschlossene Züge als offener Zug zum Start, da epaint nur dort spitze Ecken kappt); Mittellinien: nur kompakte Verzweigungsgruppen (≤ 4 Pixel, ≤ 2 px) werden zu einem Mittelpunkt, an größeren Klumpen (verschmolzene Schraffur) endet jede Linie an ihrem Anschlusspixel; Brücken werden je Knoten höchstens einmal zusammengezogen und verschieben nur nahe Enden – keine Sterne aus Linien, die zu einem Punkt laufen; **Mittellinien** statt Umrissen für Strichzeichnungen und Handschrift: Ausdünnen (Zhang-Suen, Treppenstufen entfernt), Skelett in Linienzüge zwischen End- und Verzweigungspunkten zerlegt (benachbarte Verzweigungspixel = ein Knoten), Fransen kürzer als ¾ der geschätzten Strichbreite verworfen, aufgespaltene Kreuzungen zusammengezogen, gerade durchlaufende Arme verbunden (ein X ergibt zwei Linien) | ✅ |
| LF-22 | Fangen | Raster 1 mm bzw. 1/16 Zoll (in Maschinenkoordinaten gerundet); Objektfang an Knoten, Mitten und Kanten mit Ausrichtungslinien (Alt = aus) | ✅ |
| LF-23 | Laschen/Stege | Anzahl und Breite je Kontur, optional nur Außenkonturen; **von Hand setzen** mit dem Werkzeug *Laschen setzen* (Klick auf eine geschlossene Kontur setzt, Klick auf eine Lasche entfernt; Vorschau unter dem Mauszeiger, Anzeige als Lücke in Laschenbreite; in Objektkoordinaten gespeichert, wandern mit dem Objekt, bleiben beim Einrechnen der Transformation erhalten; im Job auf die nächste Kontur gelegt, auch nach Schnittbreitenausgleich und über den Konturanfang hinweg; ersetzen an ihrer Kontur die automatischen; „Laschen entfernen“ für Auswahl oder alles) | ✅ |
| LF-24 | QR- und Strichcodes | Werkzeug *QR-/Barcode* (Q): QR-Code (Fehlerkorrektur L/M/Q/H, WLAN-Vorlage), Data Matrix, Code 128 (Zeichensatz B/C automatisch), Code 39, EAN-13, EAN-8, UPC-A (Prüfziffer ergänzt bzw. geprüft); Modulgröße, Strichhöhe, Klartext unter 1D-Codes; Module werden zu Umrissen zusammengefasst (lückenlose Füllung); **zusätzlich:** Strichbreiten-Ausgleich für den Laserpunkt und Invertieren mit Ruhezone für Material, das hell graviert (eloxiertes Aluminium, Schiefer); Inhalt mit denselben Platzhaltern wie variabler Text (Seriennummern, Datenliste), bleibt bearbeitbar; Größe und Fehler werden im Dialog sofort angezeigt | ✅ |
| LF-25 | Bereinigen | *Anordnen → Bereinigen* (Auswahl oder alle sichtbaren Pfade): offene Pfadstücke je Ebene verbinden (Enden innerhalb einer Toleranz, Richtung wird angepasst, Kurven bleiben erhalten) und entstandene Ringe schließen; doppelte Linien löschen (auch gegenläufig und über Objekte hinweg, Pfade werden an entfernten Stellen aufgetrennt, leere Objekte gelöscht); **Formen vereinfachen** (*Anordnen → Formen vereinfachen…*: Knoten reduzieren nach Douglas-Peucker mit Toleranz in mm, wahlweise Glätten zu Kurven, Ecken über 65° bleiben; gleicher Code wie beim Nachzeichnen, Meldung „vorher → nachher Knoten“) | ✅ |
| LF-26 | In Bitmap umwandeln | *Anordnen → In Bitmap umwandeln…*: Auswahl mit wählbarer Auflösung (dpi) in ein Graustufenbild rechnen – Formen gefüllt (Gerade-Ungerade je Objekt, Objekte vereinigt, Kanten geglättet über 4 Unterzeilen und anteilige Randpixel) oder als Kontur, offene Pfade mit Strichbreite, Bilder (samt Anpassung und Zuschnitt) abdunkelnd überlagert; Ergebnis auf einer Bildebene, Originale wahlweise behalten, Größenanzeige und Grenze 60 Mio. Pixel | ✅ |
| LF-27 | Motiv-Bibliothek | Reiter *Bibliothek* rechts: Auswahl samt Ebenen-Einstellungen als Motiv ablegen (`.vlume` im Einstellungsordner `library`), Vorschaubilder, Suche, Klick fügt in der Mitte der Ansicht ein (unbenutzte Ebenen übernehmen die Einstellungen des Motivs, Texte bleiben bearbeitbar), Umbenennen, Löschen mit Rückfrage, Ordner öffnen (Motive lassen sich als Dateien weitergeben) | ✅ |
| LF-28 | Verschachteln | *Anordnen → Verschachteln…*: ausgewählte Teile (Gruppen bleiben zusammen) platzsparend auf die Arbeitsfläche oder die größte ausgewählte geschlossene Form (Reststück) legen; Mindestabstand, Rand, Drehung (keine/180°/90°/45°), kleine Teile in Löcher größerer; gepackt an der Nullpunkt-Ecke, größte Teile zuerst; eigenes Rasterverfahren (berührte Zellen zählen, dadurch keine Überlappung), rechnet im Hintergrund, nicht passende Teile bleiben liegen und werden gemeldet | ✅ |
| LF-29 | Schlitze anpassen | *Anordnen → Schlitze anpassen…*: Kerben und Langlöcher einer Breite (± Toleranz) symmetrisch auf eine neue Breite bringen, z. B. bei anderer Materialstärke; erkannt werden U-Formen aus geraden Kanten mit parallelen Randkanten, deren Inneres leer ist (Materialseite über Umlaufsinn und Verschachtelungstiefe), gleich breite Zapfen bleiben; Kurven und Objekttransformation bleiben erhalten | ✅ |
| LF-29a | Ecken abrunden | *Anordnen → Ecken abrunden…*: Ecken zwischen zwei geraden Linien ab einem Knickwinkel durch einen tangentialen Kreisbogen (Radius) oder eine Fase (Länge je Kante) ersetzen, konvex wie konkav, offene und geschlossene Pfade; zu kurze Kanten verkleinern den Radius, benachbarte Ecken teilen sich die Kante; gerechnet in Dokument-mm (auch bei verzerrt skalierten Objekten kreisrund); im Knotenwerkzeug einzelne Ecke „Abrunden“/„Abschrägen“ mit einstellbarem Radius | ✅ |
| LF-29b | Verzerren | *Anordnen → Verzerren…*: Auswahl in ein Viereck (**Perspektive**, vier Eckgriffe, projektive Abbildung – Geraden bleiben gerade) oder in eine **Hülle** (Ecken und Kantenmitten, quadratisches Serendipity-Element – Kanten werden zu Bögen) ziehen; Griffe auf der Arbeitsfläche mit Rasterfang, Live-Vorschau mit Hilfsraster, Wechsel der Art behält die Form, überkreuzte/umgeklappte Griffe werden rot gemeldet und nicht übernommen; Kurven (bei der Hülle auch Linien) werden adaptiv in kubische Stücke zerlegt (≤ 0,01 mm Abweichung, Geraden bleiben Linien), Texte und Grundformen werden zu Kurven, Bilder bleiben unverändert; Enter übernimmt als ein Rückgängig-Schritt, Esc bricht ab | ✅ |
| LF-29c | Box-Generator | *Anordnen → Generatoren → Box-Generator…*: Box mit Fingerzinken aus Breite/Tiefe/Höhe (Außen- oder Innenmaße), Materialstärke und gewünschter Zinkenbreite (je Kante auf eine ungerade Anzahl gleich breiter Zinken gerundet), wahlweise ohne Deckel; Vorder-/Rückwand mit Zinken an allen Kanten, Seiten mit Aussparungen an den senkrechten Kanten, Boden/Deckel ringsum Aussparungen, sodass jedes Wandstück genau einer Platte gehört (Test: Plattenvolumen = Wandvolumen); Prüfung zu kleiner Boxen und zu schmaler Zinken mit Hinweis; Live-Vorschau; Platten zeilenweise auf der Arbeitsfläche ausgelegt, als Gruppe auf der aktuellen Ebene; Schnittbreite über die Ebene | ✅ |
| LF-29d | Biegescharnier | *Anordnen → Generatoren → Biegescharnier…*: ausgewählte geschlossene Formen (auch mehrere, mit Löchern nach Gerade-Ungerade-Regel) mit versetzten Schnittreihen füllen – Schnittlänge, Steg, Linienabstand, Richtung (senkrecht/waagrecht/frei); Nachbarreihen um eine halbe Periode versetzt, Reststücke unter 0,5 mm entfallen; Vorschau mit Anzahl und Gesamtlänge; Ergebnis als ein Objekt auf der aktuellen Ebene, Bereichsform wahlweise entfernt | ✅ |
| LF-29e | Schablonenstege | *Anordnen → Schablonenstege…*: Innenteile von Löchern (O, A, B …) je Loch mit zwei Stegen durch die Lochmitte über die angrenzenden Flächenstücke festhalten (Stegbreite, Richtung senkrecht/waagrecht/frei); Löcher über die Verschachtelungstiefe erkannt, deckungsgleiche Stege vorher vereinigt; auch für Texte (werden zu Kurven) und Gruppen; rückgängig machbar | ✅ |
| LF-29f | Puzzle-Generator | *Anordnen → Generatoren → Puzzle…*: Schnittlinien für ein Puzzle (Spalten × Zeilen, Nasengröße, Unregelmäßigkeit, Rahmen mit Eckenradius), z. B. über ein graviertes Foto – übernimmt beim Öffnen Lage und Größe der Auswahl; je innerer Rasterlinie ein durchgehender Linienzug, Nasen aus kubischen Bézierkurven (eigene Form: schmaler Hals, breiter Kopf), zufällig gerichtet/verschoben, an der kleineren Teileseite ausgerichtet; reproduzierbar über einen Startwert („Neu würfeln“); Vorschau; Schnitte und Rahmen als Gruppe | ✅ |
| LF-29g | Schnittbreite ermitteln | *Anordnen → Generatoren → Schnittbreite ermitteln…*: Testkamm (Anzahl × Breite der Streifen, Länge) auf der aktuellen Ebene erzeugen – Rahmen plus Trennschnitte, die in der Kammmitte beginnen (dadurch „innen vor außen“) und 0,5 mm über den Rahmen hinauslaufen; nach dem Schneiden die zusammengeschobenen Streifen (k = (n·w + k₀ − Messwert)/n, k₀ = beim Test schon eingestellte Schnittbreite) oder den Spalt im Rahmen (k = Spalt/(n + 1)) messen, Plausibilitätsprüfung 0–2 mm; Ergebnis mit einem Klick als Schnittbreite der Ebene übernehmen (rückgängig machbar) | ✅ |
| LF-29h | Zahnräder | *Anordnen → Generatoren → Zahnräder…*: Stirnrad mit Evolventenverzahnung aus Modul, Zähnezahl (6–300), Eingriffswinkel (14,5°/20°/25° oder frei), Flankenspiel (je Rad zur Hälfte) und Bohrung, wahlweise mit Gegenrad gleichen Moduls; Kopfhöhe 1·m, Fußhöhe 1,25·m, unter dem Grundkreis radiale Flanke; Prüfung spitzer Zähne und zu großer Bohrung, Warnung bei Eingriffsstörung (zu wenige Zähne); Anzeige von Teilkreis-/Kopfkreis-Ø, Achsabstand und Übersetzung; Vorschau des Paars im Eingriff, auf der Arbeitsfläche mit Abstand nebeneinander als Gruppe; Test: das Paar dreht sich über eine Zahnteilung ohne Überschneidung und mit Eingriff | ✅ |
| LF-29i | Tangentialkreise | *Anordnen → Generatoren → Tangentialkreise…* bei drei ausgewählten Kreisen (auch importierte, skalierte und verschobene Kreise; erkannt über Kreisanpassung, Ellipsen nicht): alle Kreise, die alle drei von außen oder innen berühren (Problem des Apollonius, bis zu acht Lösungen; auch bei Mittelpunkten auf einer Geraden), als helle Vorschläge auf der Arbeitsfläche; Zeiger hebt hervor, Klick übernimmt auf die aktuelle Ebene, Umschalt für mehrere, Esc beendet | ✅ |

### 4.3 Ebenen und Laser-Einstellungen
| LF | Funktion | Umsetzung | Stand |
|---|---|---|---|
| LF-30 | 30 Farbebenen | eigene Palette, Klick weist Auswahl zu; unter der Liste nur eine Schnelleinstellung der gewählten Ebene (Modus, Geschwindigkeit, Leistung, Durchgänge); **alle Einstellungen im Ebenenfenster** (Rechts- oder Doppelklick auf die Ebene bzw. „Einstellungen…“) mit sofort wirksamen Änderungen, OK und Abbrechen (stellt den Stand beim Öffnen wieder her) | ✅ |
| LF-31 | Modi | Linie, Füllen, Versatz-Füllen, Bild; **Unterebenen**: beliebig viele weitere Bearbeitungen derselben Objekte je Ebene (z. B. Füllen, dann Kontur schneiden) mit eigenen Werten und eigenem Ausgabe-Schalter, Reiter in den Ebeneneinstellungen, „Gravieren vor Schneiden“ gilt je Bearbeitung; eine Unterebene im Modus Bild rastert nur die Bilder; LightBurn „Füllen + Linie“ wird als Füllen mit Linien-Unterebene übernommen | ✅ |
| LF-32 | Basiswerte | Geschwindigkeit, Leistung max./min., Durchgänge, Ausgabe, Luft (M8/M9); **Konstante Leistung (M3)** je Bearbeitung im Modus Linie, auch wenn das Gerät sonst M4 nutzt (G-Code schaltet je Block um, GRBL/Marlin); **Leistung je Objekt** in Prozent der Ebenenleistung (Eigenschaftenleiste, z. B. für Materialtests auf einer Ebene) | ✅ |
| LF-33 | Füllen | Zeilenabstand (mit dpi-Anzeige), Winkel, **Winkelschritt je Durchgang** (jeder weitere Durchgang mit gedrehtem Füllwinkel gegen Rillen bei tiefen Gravuren), bidirektional, Kreuzschraffur, Overscan; Gerade-Ungerade-Regel (Löcher bleiben frei); Füllreihenfolge alle zusammen / Gruppen einzeln / Formen einzeln (Außenkontur mit ihren Löchern, nächstgelegenes Teil zuerst, gemeinsames Zeilenraster; aus LightBurn `scanOpt`); **Stempel-Rampe** (Leistung steigt mit dem Abstand zum nächsten Rand von Mindest- auf Höchstleistung, Stufen 0,5 %, wahlweise nur an der äußersten Kontur; Kantenabfrage über ein Raster) | ✅ |
| LF-34 | Bildmodi | **Weiße Lücken im Eilgang** (Maschineneinstellung: Lücken innerhalb einer Bildzeile über 5 mm plus zweimal Overscan werden mit Auslauf verlassen, im Eilgang G0 überfahren und mit Anlauf wieder betreten; gebrannte Strecken bleiben gleich), **3D-Schichten** (Durchgang k von n graviert nur, was dunkler als k/n ist – dunkle Stellen werden tiefer; Durchgänge = Tiefenstufen, mit Z-Schritt je Durchgang), **Durchreichen** (fertiges S/W-Bild: nächstes Pixel, keine Anpassung, kein Dithering; Knopf „Zeilenabstand an Bild anpassen“ mit der Bildauflösung), Schwellwert, Floyd-Steinberg, Jarvis, Stucki, Atkinson, Burkes, Sierra, Bayer 8×8, Graustufen; Negativ; **Halbton** (runde Punkte, deren Fläche dem Grauwert entspricht, Rasterweite in mm und Winkel einstellbar) und **zusätzlich Linienraster** (Linien mit grauwertabhängiger Breite, Kupferstich-Optik); **Skizze (Bleistift)** (jeder Punkt wird mit seiner weichgezeichneten Umgebung verglichen – Flächen hell, Kanten auf ihrer dunklen Seite und feine Strukturen dunkel, dunkle Bereiche leicht schattiert, danach Jarvis; Strichbreite in mm; Weichzeichner aus drei Kastenfiltern, Aufwand unabhängig von der Breite); **Punktbreiten-Korrektur** (gebrannte Strecken an Übergängen zu „aus“ um die halbe Punktbreite gekürzt, Einzelpunkte bleiben als kurzer Punkt); **Bearbeitetes Bild speichern** (Rechtsklick auf ein Bild: PNG genau so, wie es graviert wird – ein Pixel je Rasterpunkt, Werte der Bild-Bearbeitung seiner Ebene, dpi im Dateinamen) | ✅ |
| LF-35 | Bildanpassung | Helligkeit, Kontrast, Gamma, live in der Ansicht; **Entrauschen** (Medianfilter, Radius in mm auf dem Werkstück, gleitendes Histogramm; vor dem Schärfen); **Schärfen** (Unscharfmaskierung 0–300 %, Radius in mm auf dem Werkstück; wird auf dem Gravurraster vor den Tonwerten gerechnet, an Bild- und Zuschnitträndern ohne Saum, gilt auch für Ansicht, SVG-Export und Nachzeichnen); **Bild mit Form zuschneiden** (Bild + geschlossene Formen auswählen, Zuschnitt wird im Bild gespeichert, außerhalb weder angezeigt noch graviert – auch im Negativ-Modus – noch nachgezeichnet; „Zuschnitt aufheben“ stellt das ganze Bild wieder her) | ✅ |
| LF-36 | Reihenfolge | Ebenen verschieben; **zusätzlich „Gravieren vor Schneiden“** (Bild/Füllen vor Schnitten) und **„Gruppen nacheinander fertigstellen“** (jede Gruppe mit allen Ebenen, bei optimierter Reihenfolge die nächstgelegene zuerst; Ungruppiertes als eine Einheit); **„An Ecken beginnen“** (geschlossene Konturen starten am nächstgelegenen Knoten mit mindestens 30° Knick, ohne Ecken am nächsten Punkt – Naht, Überschnitt und Einlauf fallen dort weniger auf); **„Überlappende Linien entfernen“** mit Toleranz (Linienebenen: gemeinsame Kanten aneinanderliegender Teile und doppelte Formen nur einmal schneiden, auch teilweise Überdeckung; das zuerst gezeichnete Stück bleibt, die übrigen Konturen werden an diesen Stellen geöffnet; Gittersuche, 900 aneinanderliegende Quadrate in Bruchteilen einer Sekunde) | ✅ |
| LF-37 | Materialbibliothek | Material/Stärke/Titel/Notiz, Suche, Import/Export (`.vlmat`), Übernehmen auf Ebene | ✅ |
| LF-38 | Z/Kerf | Schnittbreitenausgleich; Z-Versatz und Absenkung je Durchgang (nur mit Z-Achse im Profil); **Überschnitt** (geschlossene Konturen laufen über den Startpunkt hinaus, höchstens eine Runde) und **Perforieren** (abwechselnd Schnitt- und Lückenlänge, Lücken im Vorschub mit Laser aus, läuft über Ecken weiter); **Ein-/Auslauf** an geschlossenen Konturen (Länge je mm, Winkel 0–90°; setzt im Abfall an – außen bei Teilen, innen bei Löchern, ermittelt über die Verschachtelungstiefe) | ✅ |
| LF-39 | Testmuster | Materialtest: zwei Achsen aus Geschwindigkeit, Leistung, Durchgänge, Zeilenabstand, Fokus; beschriftet, Vorschau, Feld als Material speichern | ✅ |

### 4.4 Maschinensteuerung
| LF | Funktion | Umsetzung | Stand |
|---|---|---|---|
| LF-40 | Verbindung | Anschlussliste mit USB-Kennung, Baudrate aus Profil, automatische Abfrage `$I` und `$$` | ✅ |
| LF-40a | GRBL-Parameter | *Laser → GRBL-Parameter…*: alle Werte aus `$$` mit Beschreibung und Einheit (GRBL 1.1, unbekannte Nummern ohne Beschreibung), Werte ändern (geänderte blau, ungültige rot umrandet), nur abweichende gültige Werte als `$n=Wert` schreiben und danach neu lesen – nur verbunden und ohne laufenden Job; Sichern als Textdatei, Laden aus Sicherung oder kopierter `$$`-Ausgabe (Kommentare, `ok` werden übergangen, Fehler mit Zeilennummer), Änderungen verwerfen; Test gegen den eingebauten Simulator | ✅ |
| LF-41 | Status und Konsole | Zustand, Position (WPos/MPos+WCO) alle 200 ms, Fehler- und Alarmcodes mit deutschem Text, Konsole mit Schnellbefehlen und eigenen **Makro-Knöpfen** (Name + G-Code-Zeilen, in den Einstellungen gespeichert, Rechtsklick bearbeitet/entfernt, nur verbunden und ohne laufenden Job) | ✅ |
| LF-42 | Referenzfahrt, Entsperren, Jog | `$H`, `$X`, `$J=` mit Schrittweite und Geschwindigkeit, Richtungen passend zur Nullpunkt-Ecke, Jog-Abbruch, „Laser zur Auswahl fahren“ (Job-Ankerpunkt, absolute Koordinaten); **Mittelpunkt finden** (*Laser → Mittelpunkt finden…*: Kopfpositionen am Werkstückrand übernehmen, Mitte als Ausgleichskreis aus ≥ 3 Punkten mit Durchmesser oder als Mitte zweier Punkte; zur Mitte fahren, als Benutzer-Ursprung setzen oder Kreis bzw. Mittelkreuz ins Projekt übernehmen) | ✅ |
| LF-43 | Rahmen | Umriss der Ausgabe abfahren (Laser aus oder ≤ 5 % laut Profil), Anfahrt immer im Eilgang; als Rechteck oder als **Umriss-Rahmen** (konvexe Hülle aller gelaserten Strecken, folgt runden und schrägen Formen); **Rahmen wiederholen** (Schalter neben den Rahmen-Knöpfen: nach jedem Durchgang startet der Rahmen ohne Meldung erneut, bis „Stopp“ gedrückt oder der Schalter ausgeschaltet wird – dann endet er nach der laufenden Runde; zum Ausrichten des Materials, Durchgang im Hinweis) | ✅ |
| LF-44 | Job-Steuerung | Start, Pause (`!`), Fortsetzen (`~`), Stopp (Feed-Hold + Soft-Reset), Fortschritt, Restzeit; **fremde G-Code-Datei senden** (*Laser → G-Code-Datei senden…*: Kommentare, Leerzeilen, `%` und BOM entfernt, Bestätigung mit Warnhinweis, Inhalt ungeprüft, Restzeit aus dem Fortschritt hochgerechnet) | ✅ |
| LF-44a | Störungen während des Jobs | **Neustart der Steuerung** (Begrüßung mitten im Job, z. B. Stromausfall): keine weiteren Zeilen, Soft-Reset verwirft bereits Gesendetes, Job abgebrochen mit Hinweis auf Position/Referenzfahrt. **Kritischer Alarm** (Endschalter, „Reset to continue“): Job abgebrochen, Steuerung wird automatisch zurückgesetzt (höchstens alle 3 s), damit Entsperren wieder angenommen wird; im Alarm gelten unbeantwortete Zeilen nach 3 s als verloren. **Keine Antwort** auf die Statusabfrage seit 4 s: Warnung (USB-Kabel, Stromversorgung), Entwarnung sobald wieder Daten kommen; ohne laufenden Job wird die Zählung der unterwegs befindlichen Zeilen dann zurückgesetzt. **Zeichensalat** (falsche Baudrate): Hinweis auf die Baudrate, unverständliche Zeilen nur gekürzt in der Konsole, Zeilen ohne Ende höchstens 16 KB. Alle Fälle sind im Simulator nachstellbar (`$SIM=REBOOT`, `$SIM=LIMIT`, `$SIM=HANG=<ms>`, `$SIM=NOISE`) und getestet | ✅ |
| LF-45 | Job-Ursprung | Absolut, Benutzer-Ursprung, aktuelle Position (G91 mit fehlerfreier Rundung), 9 Ankerpunkte; außer bei „Absolut“ zeigt ein grün gestrichelter Rahmen auf der Arbeitsfläche, wo der Job tatsächlich landet | ✅ |
| LF-45a | Startsperre nach einem Job | Nach dem Jobende steht „Job starten“ oft unter dem Mauszeiger; ein Klick zählt erst, wenn der Zeiger den Knopf nachweislich verlassen hat (Zeigerlage, nicht egui-„hovered“ – das meldet den neu erschienenen Knopf im ersten Bild als nicht überfahren) und 1,5 s vergangen sind (sonst Hinweis) – gegen versehentliche Neustarts durch einen Tipp-Klick des Touchpads beim Weiterbewegen; getestet mit vollständigem Joblauf im Simulator | ✅ |
| LF-45b | Laser per Klick verfahren | Reiter *Bewegen* → „Laser per Klick verfahren“ (Fadenkreuz, jeder Klick fährt den ausgeschalteten Laser dorthin, begrenzt auf die Arbeitsfläche, Esc beendet); einzeln per Rechtsklick → „Laser hierher fahren“; nur verbunden, ohne Job, mit absoluten Koordinaten und ohne Drehachse (sonst Begründung) | ✅ |
| LF-45c | Job fortsetzen | Nach einem Abbruch (Endschalter, Stopp, Verbindung) speichert VectorLume Job, bestätigte Zeilen und Kopfposition; *Laser → Job fortsetzen…* (bzw. Knopf unter „Job starten“) schlägt die Stelle vor der zuletzt gefahrenen Zeile vor (Kopfposition gegen die Wege der letzten 40 bestätigten Zeilen, GRBL-Planer), ohne gespeicherten Abbruch per Regler, Pfeilen oder Y-Lage der ersten Linie; Markierung auf der Arbeitsfläche, „Laser dorthin fahren“, Anteil erledigt und Restzeit. Fortgesetzt wird nur am Beginn einer Leerfahrt nach gebranntem Weg; vorangestellt werden Einheiten, G90, M5, Anfahrt mit Laser aus, Luft, M3/M4 S0, die erste Zeile erhält Bewegungsart, Vorschub und Leistung ausdrücklich. Nicht bei G91, A-Achse oder verschobenem Nullpunkt; Start gesperrt, solange die Steuerung Alarm meldet. Nach Endschalter-Alarm erklärt ein Fenster Ursache und nächste Schritte | ✅ |
| LF-45d | Rand der Arbeitsfläche | Leerfahrten (Anlauf/Overscan) werden auf die Arbeitsfläche begrenzt, wenn der gebrannte Weg darauf liegt – nur dort, wo sie hinausreichen, mit Hinweis (Strecke, Abstand für vollen Anlauf). Reicht der Weg dennoch hinaus, nennen die Warnungen vor dem Start Seite und Strecke, die Ursache (Motiv oder nur Anlauf) und die Folge (Endschalter, Alarm 1, ohne Endschalter Schaden am Gerät); der Startdialog warnt rot vor Einklemmen | ✅ |
| LF-46 | Maschinenprofil | **Mehrere Geräte:** Liste in den Maschineneinstellungen (Neu, Duplizieren, Löschen mit Rückfrage, Import/Export als `.vldevice`), Umschalten auch im Laser-Bereich (nur getrennt), ältere Einstellungen werden zum ersten Gerät; „Neu“ öffnet den Einrichtungsassistenten, **Vorlage übernehmen…** setzt Steuerung, Fläche, Nullpunkt, S-Max und M3/M4 eines Katalog-Geräts (Name, Drehachse, Scan-Versatz, Umkehrspiel und Baudrate bleiben); je Gerät Fläche, Nullpunkt-Ecke, S-Max, M3/M4, Eilgang, Beschleunigung, Luft-Befehle, Empfangspuffer, Rahmen, Umkehrspiel X/Y; „Werte vom Gerät“ (`$30`, `$130/$131`, `$110`, `$120`); **Scan-Versatz:** Tabelle Geschwindigkeit → gemessener Versatz zwischen hin- und zurückgefahrenen Zeilen, jede Füll- und Bildzeile (auch im Materialtest) wird um die Hälfte gegen ihre Fahrtrichtung verschoben; linear interpoliert, außerhalb proportional zur Geschwindigkeit, leer = aus | ✅ |
| LF-46a | Einrichtungsassistent | **Pflicht wie bei LightBurn:** Eine Neuinstallation hat kein Gerät; solange keines eingerichtet ist, öffnet sich der Assistent bei jedem Start (ohne Schließkreuz, nur „Später einrichten“ mit Erklärung), „Verbinden“ und „G-Code speichern“ (auch Materialtest, Umkehrspiel) öffnen ihn statt zu arbeiten, die Seitenleiste zeigt „Kein Laser eingerichtet“ mit Knopf, die Maschineneinstellungen nur Einrichten/Importieren. Einstellungen vor 0.19 (ohne `settings_version`) übernehmen ihr Profil als erstes Gerät. Schritte: 1 **Laser** aus dem Katalog (LF-46b, nach Hersteller gruppiert, Suche über Hersteller/Modell/Steuerung, Hinweis je Eintrag, Liste nicht unterstützter Laser; ohne Wahl kein „Weiter“), 2 Verbindung (Anschluss oder Netzwerkadresse; verbindet mit Steuerung und Baudrate des neuen Geräts, liest bei GRBL Arbeitsfläche `$130/$131` und S-Max `$30`, warnt bei `$32=0`; überspringbar), 3 Steuerung, Arbeitsfläche, Nullpunkt-Ecke als 2×2-Auswahl wie von oben gesehen, S-Max, M4/M3, 4 Name mit Zusammenfassung und Hinweis auf Rahmen-Prüfung, Umkehrspiel und Schnittbreite. Das Ergebnis kommt als Gerät dazu und wird aktiv; Abbrechen ändert nichts (eine vom Assistenten aufgebaute Verbindung wird getrennt). UI-Test: Neuinstallation → Verbinden gesperrt → Suche „s30 ultra“ → Simulator liest 400 × 400 → Gerät gespeichert | ✅ |
| LF-46b | Gerätekatalog | `vl_cam::catalog`: allgemeine Einträge (GRBL-Laser, GRBL mit M3, FluidNC/grblHAL, Marlin, Smoothieware) und Vorlagen für Sculpfun (SF-A9, S9, S10, S30-Reihe, iCube), Ortur (Laser Master 2/2 Pro/3/H10, Aufero), Atomstack (A5…A40/S/X-Reihen), xTool D1/D1 Pro, Creality Falcon/Falcon2, Two Trees, Longer, NEJE 3 Max, Comgrow Z1 und K40 mit GRBL- bzw. Smoothieware-Steuerung: Steuerung, Arbeitsfläche, Nullpunkt-Ecke, S-Max, M3/M4; übrige Werte aus der allgemeinen Vorlage (`MachineProfile::default()`, GRBL 400 × 400, vorne links). Die Flächen sind Herstellerangaben und Ausgangswerte – beim Verbinden gelten `$130/$131`. Nicht unterstützt und so angezeigt: Ruida, Trocen/TopWisdom/Leetro, EZCAD-Galvo, xTool-Geräte mit eigenem Protokoll, Glowforge, K40 mit M2-Nano-Platine. Eigene Zusammenstellung aus öffentlich bekannten Gerätedaten | ✅ |
| LF-46c | Umkehrspiel | **Ausgleich** (`gcode::Emitter::plan`): je Achse wird die Fahrtrichtung verfolgt; bei negativer Richtung fährt der Motor um das Spiel weiter (Ziel − b), an jeder Umkehr innerhalb einer Linienebene fährt ein Aufholzug mit derselben Leistung an Ort und Stelle (keine Unterbrechung, keine zusätzliche Fortsetzungsstelle). Vor der ersten Kontur stellt eine Anfahrt (≥ 2 × Spiel, zur Mitte des Jobs hin) einen bekannten Zustand her. Füll- und Bildzeilen bleiben unverändert (dort wirkt der Scan-Versatz), Rahmen werden ausgeglichen; absolut nie unter 0 (Softlimits), Rückfahrt zum Ursprung ohne Ausgleich. Mit Drehachse an Y gilt nur X. Höchstens 2 mm. **Messen** (*Laser → Umkehrspiel messen…*, `vl_cam::backlash_test`): Nonius je Achse – obere Reihe Teilung 1 mm aus Richtung −, untere 1,05 mm aus Richtung + angefahren (Anlauf 2,5 mm), Mittelstriche und jeder fünfte länger, „+“/„−“ markieren die Seiten; Ablesung k Striche → Spiel ± k · 0,05 mm, „Übernehmen“ schreibt ins Profil; Muster läuft mit dem eingestellten Ausgleich (misst den Rest), Position in Maschinenkoordinaten. Tests: G-Code auf einer simulierten Mechanik mit Spiel (Kopf h ∈ [m, m + b]) ergibt exakt die gezeichneten Punkte, ohne Ausgleich nicht; Nonius-Ablesung auf der Mechanik ergibt das eingestellte Spiel für alle vier Nullpunkt-Ecken | ✅ |
| LF-47 | Simulator | GRBL-Nachbildung mit 128-Byte-Puffer, Planer (15), Echtzeitbefehlen, Alarm nach Reset, Störfällen für Tests (LF-44a) | ✅ |
| LF-48 | weitere Steuerungen | Marlin 2.1 (Laser im Inline-Modus `M3/M4 I`, S bis 255, Senden und Warten auf `ok`, Jobende per `M400`, Position per `M114`, Pause im Programm, Stopp `M410`+`M5`, Referenzfahrt `G28`), Smoothieware (S 0…1, Statusabfrage `?`, Stopp Strg-X mit `M112` als Rückfall, Freigabe `M999`); beide experimentell, da ohne Hardwaretest; Ruida, Trocen, TopWisdom, Galvo ⏳ | 🟡 |
| LF-49 | Netzwerk | TCP/Telnet für FluidNC, grblHAL, ESP3D: Eintrag „Netzwerk“ mit Adresse (Standard-Port 23), alle Steuerungsarten | ✅ |
| LF-50 | Drehachse, Kamera, Drucken & Schneiden | Drehachse: Rollen oder Futter, statt Y-Motor oder als A-Achse, Weg je Umdrehung, Rollen-/Werkstückdurchmesser (auch als Umfang), Richtung; Y wird um den Ankerpunkt auf den Achsweg umgerechnet (Job, Rahmen, Verfahren), Prüfung Motivhöhe ≤ Umfang, Testdrehungen; **Kamera:** Webcam oder **Netzwerkkamera** (Bild-Adresse `http://…`, Schnappschuss JPEG/PNG oder erstes Bild eines MJPEG-Stroms, optional `benutzer:passwort@` als Basic-Anmeldung, IPv6 in Klammern, ohne HTTPS; eigener schlanker HTTP/1.0-Abruf mit Zeitlimit) – Einzelbild oder live alle 0,3 s – oder Foto der Arbeitsfläche, Ausrichten über vier Passpunkte (Bettlage in Maschinenkoordinaten, Klick ins Bild; „Ausrichtmarken lasern“ brennt Kreuze an diesen Stellen), perspektivische Entzerrung (Homographie) und halbtransparente Anzeige unter dem Raster; **Als Bild ins Projekt**: entzerrtes Kamerabild (Bereich der Auswahl, sonst die ganze Arbeitsfläche, 10 Pixel/mm) als Graustufenbild auf einer freien Ebene ohne Ausgabe, z. B. zum Nachzeichnen einer aufgelegten Skizze; **Wölbung ausgleichen**: radiale Objektivkorrektur für Weitwinkel-/Fischaugen-Kameras (Divisionsmodell mit einem Koeffizienten, in beide Richtungen geschlossen lösbar; Regler mit Live-Anzeige, die angeklickten Passpunkte werden vor der Homographie entzerrt und bleiben gültig); **Drucken & Schneiden** (*Laser → Drucken & Schneiden…*): zwei Passermarken (Kreuz mit Kreis, eigene Ebene ohne Ausgabe) einfügen oder im Entwurf wählen (Mitte der Auswahl oder Klick mit Objektfang), dieselben Marken auf dem Material per Laserposition, Klick (z. B. ins Kamerabild) oder Zahleneingabe; „Hinfahren“ zur Entwurfsmarke als Startpunkt fürs Nachjustieren; Ausrichten der Auswahl bzw. des ganzen Entwurfs durch Drehen, Verschieben und wahlweise gleichmäßiges Skalieren (ohne Skalieren treffen sich die Mitten), Anzeige von Verschiebung/Drehung/Maßstab mit Warnung ab 2 % Maßstabsabweichung, Startposition wird auf absolute Koordinaten gestellt | ✅ |

### 4.5 Vorschau und Optimierung
| LF | Funktion | Umsetzung | Stand |
|---|---|---|---|
| LF-60 | Vorschau | Werkzeugweg, Rasterbilder, Leerfahrten, Laserweg, Laufzeit (Beschleunigungsmodell), Zeilenzahl | ✅ |
| LF-61 | Optimierung | nächster Nachbar mit Bounding-Box-Vorfilter, Startpunkt auf geschlossenen Konturen frei wählbar, offene Pfade werden umgedreht, „innen vor außen“ als Abhängigkeitsgraph; ist „innen vor außen“ (oder die Optimierung) aus und liegt auf einer Schneidebene eine geschlossene Kontur in einer anderen, weist der Job beim Start darauf hin (Teile können vor ihren Löchern herausfallen) | ✅ |
| LF-61a | Schnittreihenfolge per Klick | *Anordnen → Schnittreihenfolge per Klick…*: Formen auf Ebenen mit Ausgabe nacheinander anklicken (erneut klicken nimmt heraus, Rücktaste den letzten Klick zurück); jede Form zeigt schon dabei ihre Nummer innerhalb ihrer Ebene (angeklickt gefüllt in Ebenenfarbe, übrige umrandet), dazu eine Hinweiszeile. Eingabe übernimmt: angeklickte zuerst in Klickfolge, dann die übrigen wie bisher (ein Rückgängig-Schritt); „Schnittreihenfolge optimieren“ wird dabei ausgeschaltet und gemeldet, damit die Reihenfolge gilt. Esc bricht ab; Esc beendet auch Tangentialkreis-Vorschläge und das Setzen von Passermarken | ✅ |
| LF-62 | Bereichsprüfung | Job inkl. Overscan gegen Arbeitsfläche, Bestätigung bei Überschreitung | ✅ |
| LF-63 | Abspielbare Vorschau | Schieberegler mit Kopfmarkierung | ✅ |
| LF-64 | Handbuch | *Hilfe → Handbuch* bzw. F1: `docs/Handbuch.md` (deutsch) und `docs/Manual.en.md` (englisch, je nach Oberflächensprache) sind ins Programm eingebettet und werden ohne Zusatzbibliothek angezeigt (Überschriften, Absätze, Listen, Hinweiskästen, fett/kursiv/Code); Inhaltsverzeichnis mit Sprung zum Kapitel, Suche zeigt nur passende Kapitel; Test: beide Fassungen haben dieselbe Kapitelzahl und geschlossene Auszeichnungen | ✅ |

## 5. Daten

### 5.1 Koordinatensysteme
- **Dokument:** mm, X nach rechts, Y nach unten, (0,0) = hintere linke Ecke (Bildschirmansicht).
- **Maschine:** abhängig von der Nullpunkt-Ecke im Profil (z. B. vorne links: `x = X`, `y = Bett − Y`). Die Abbildung ist
  ihre eigene Umkehrung und wird nur an einer Stelle definiert (`MachineProfile::doc_to_machine`).
- **Ausgabe:** absolut, relativ zum Benutzer-Ursprung oder relativ zur Kopfposition (G91). Relative Bewegungen werden aus
  auf Mikrometer gerundeten Absolutwerten gebildet, dadurch summieren sich keine Rundungsfehler.

### 5.2 Projektdatei `.vlume`
JSON mit `format`, `version`, `generator` und dem Dokument (Objekte mit Transformation, Pfadsegmenten bzw. Bild als
Base64-PNG, 30 Ebenen, Ebenenreihenfolge). Ältere Dateien werden beim Laden repariert (`Document::repair`), neuere
Formatversionen werden mit Hinweis abgelehnt.

### 5.3 Einstellungen
`%APPDATA%\VectorLume\settings.json`: Geräteliste mit aktivem Maschinenprofil (inkl. Steuerung, Drehachse, Umkehrspiel;
leer bis zur Einrichtung), `settings_version` (fehlt vor 0.19 → Profil wird erstes Gerät), Job-Optionen, Design, letzte
Dateien, Netzwerkadresse, Jog-Schritt, Sicherheitshinweis bestätigt, Kamera, Sprache. Mit `VECTORLUME_CONFIG_DIR` lässt
sich ein anderer Ordner verwenden (Tests).

### 5.4 Sprache der Oberfläche
Deutsch und Englisch, umschaltbar unter *Ansicht → Sprache* ohne Neustart; beim ersten Start gilt die Sprache des
Systems (`sys-locale`). Die Texte stehen im Quelltext auf Deutsch und werden zur Laufzeit nachgeschlagen
(`app/src/i18n.rs`, Tabelle `app/src/i18n_en.rs`): `tr("…")` für feste Texte, `trs(&format!(…))` für zusammengesetzte.
Zusammengesetzte Meldungen – auch Fehlermeldungen der Bibliotheken, die zentral bei Hinweisen und Dialogen übersetzt
werden – erkennt eine Vorlage mit `{}`; die eingesetzten Werte (Dateinamen, Zahlen, Modusnamen) bleiben erhalten und
werden ihrerseits übersetzt, wenn sie bekannt sind. Fehlt eine Übersetzung, erscheint der deutsche Text. Ein Test
prüft, dass jeder `tr`/`trs`-Text im Quelltext einen englischen Eintrag hat. Die Beschriftung des Materialtests wird in
der eingestellten Sprache gelasert; Namen von Ebenen und Objekten sind Benutzerdaten und werden nicht übersetzt.
Weitere Sprachen: eine Tabelle wie `i18n_en.rs` und ein Eintrag in `Language`.

## 6. Schnittstellen

### 6.1 GRBL
- **Streaming:** Zeichenzähl-Verfahren – es sind nie mehr Bytes unterwegs als der Empfangspuffer fasst (Standard 127).
- **Echtzeitbefehle:** `?` (alle 200 ms), `!`, `~`, `0x18` (Reset), `0x85` (Jog-Abbruch).
- **Start:** nach dem Öffnen Warten auf die Begrüßung oder 2,5 s (Arduino-Boards starten beim Öffnen neu).
- **Fehler im Job:** sofortiger Stopp mit Meldung der Zeile; Alarm beendet den Job.
- **Job fertig:** alle Zeilen bestätigt und Maschine wieder im Zustand „Idle“.

### 6.2 G-Code (GRBL-Laser-Modus)
`G21`, `G90`/`G91`, einmalig `M4 S0` (oder `M3`), danach Leistung über `S` je Bewegung, `G0` für Eilgänge,
modale Befehle und unveränderte Achsen werden weggelassen (weniger Bytes → flüssigeres Rastern). Mit Umkehrspiel im
Profil enthalten Linienebenen und Rahmen zusätzliche Aufholzüge und um das Spiel verschobene Motorkoordinaten (LF-46c). Am Ende `M5`,
Luft aus, optional Rückfahrt, im Relativmodus zurück auf `G90`. Kommentare nur ASCII, beim Senden entfernt.

### 6.3 Marlin und Smoothieware (experimentell)
- **Streaming:** Senden und Warten – eine Zeile, dann auf `ok` (auch `ok …` mit Anhang) warten. Außerhalb eines Jobs
  gilt eine Zeile nach 3 s ohne jede Antwort als beantwortet, damit die Verbindung nach einem Stopp nicht hängen bleibt.
- **Job fertig:** der Treiber hängt `M400` an; dessen `ok` kommt erst, wenn alle Bewegungen ausgeführt sind.
- **Status:** Smoothieware über `?` (auch älteres Format `<Idle,MPos:…>`); Marlin im Ruhezustand über `M114` alle
  500 ms (ohne Konsolenausgabe), während des Jobs wird der Zustand aus dem Treiber gemeldet.
- **Pause:** im Programm – es werden keine weiteren Zeilen gesendet, die Steuerung hält nach ihrem Puffer an.
- **Stopp:** Marlin `M410` (sofort mit `EMERGENCY_PARSER`) und `M5`; Smoothieware Strg-X, `M112` als Rückfallebene,
  Freigabe mit `M999`. Halt-Meldungen (`!!`, `kill()`) beenden den Job.
- **G-Code:** Marlin `M3 I`/`M4 I` (Inline-Modus: Leistung nur bei G1), S bis 255; Smoothieware ohne Einschaltbefehl,
  S als Anteil 0…1 mit bis zu vier Nachkommastellen.

### 6.4 Netzwerk
Anschluss „Netzwerk“ mit Adresse `Host[:Port]` (Standard 23): rohe TCP-Verbindung wie bei FluidNC, grblHAL und ESP3D,
für alle Steuerungsarten. Da Netzwerksteuerungen beim Verbinden nicht neu starten, wird nur 0,3 s gewartet.

### 6.5 Drehachse
Y im Dokument ist die abgewickelte Oberfläche. Ausgabe: `y' = Anker + (y − Anker) · k` mit
`k = Weg je Umdrehung / (π · Durchmesser)` (Rolle: Rollendurchmesser, Futter: Werkstückdurchmesser), bei A-Achse als
`A`-Wörter mit dem Anker bei A = 0. Gilt für Job, Rahmen und Verfahren in Y.

## 7. Sicherheitskonzept

| Risiko | Maßnahme |
|---|---|
| Laser brennt bei Leerfahrten | Laser-Modus `$32` wird beim Verbinden gelesen; bei `$32=0` Warnung und Startsperre mit Angebot `$32=1` |
| Laser bleibt nach Abbruch an | Stopp = Feed-Hold + Soft-Reset; ebenso bei Verbindungsfehler und beim Beenden des Programms |
| Befehle während des Jobs | Konsole, Jog, Referenzfahrt sind gesperrt; nur Pause/Stopp |
| Job außerhalb der Fläche | Prüfung inkl. Overscan, Bestätigung nötig |
| Rahmenfahren mit Leistung | Standard 0 %, maximal 5 %, Anfahrt immer im Eilgang |
| Laserpunkt zum Einrichten (Laser an im Stand) | Standard 0,5 %, höchstens 2 % (nach `$30` der Steuerung), Warnhinweis je Sitzung, Esc und roter Knopf, Pfeiltasten nur innerhalb der Fläche. Der Treiber schaltet selbst ab: 2 min ohne Bewegung, 3 s ohne Lebenszeichen der Oberfläche, jeder andere Befehl, unbestätigtes Ausschalten → Reset. Restrisiko: reißt USB ab, leuchtet der Punkt weiter; das Programm warnt davor |
| Ausfall im Job | Schreiben wartet bis 10 s, Standby gesperrt, verlorene Bestätigungen erkannt, `laser.log`; siehe [Fehlerprotokoll](Fehlerprotokoll.md) |
| Falsche Leistung | Startsperre, wenn `$30` und S-Max abweichen |
| Bedienfehler | Einmaliger Sicherheitshinweis (Klasse 4, Schutzbrille, Aufsicht, Belüftung) vor dem ersten Job |
| Beenden während Job | Schließen wird verhindert, Hinweis erscheint |

## 8. Qualitätssicherung

- **Maßhaltigkeit (`vl-cam/tests/precision.rs`):** Ein Teil mit drei 3,8-mm-Schlitzen und einem Loch wird unter
  fünf Drehwinkeln (0°, 37°, 90°, 180°, 293,5°), allen vier Nullpunkt-Ecken und allen drei Startarten ausgegeben; jede
  gezeichnete Ecke muss auf 1 µm im G-Code stehen und jede Schlitzbreite, aus dem G-Code nachgemessen, 3,8 mm ± 1,5 µm
  betragen. Der Schnittbreitenausgleich verschiebt jede Kante um genau die halbe Schnittbreite (0,2 mm → Schlitze
  3,6 mm, Außenmaß 60,2 × 30,2 mm, Loch 9,8 mm), auch gedreht. Ein am Werkstück gemessener Fehler von 0,2–0,5 mm stammt
  damit aus Strahlbreite und Mechanik (Schnittbreite, Umkehrspiel, LF-46c), nicht aus der Software.
- **Automatische Tests (395):** Geometrie, Pfade, Projektdatei, Dithering, Bildabtastung (auch gedreht), Schraffur mit
  Löchern und Winkeln, Rasterläufe, Reihenfolge/innen-vor-außen, Zeitschätzung, G-Code (absolut/relativ, exakte
  Rückkehr), Bereichsprüfung mit gekürztem Anlauf am Rand, Job fortsetzen (Stellen, Zustand, Abbruch per Endschalter im Simulator), GRBL-Antworten, Streaming über den Simulator inkl. Pufferüberlauf-Erkennung und Not-Stopp,
  SVG/DXF/PDF/HPGL/Bild/Schrift-Import, DXF-Export, Rückgängig, Boolesche Operationen/Versatz/Laschen, Knoten,
  Objektfang, Materialtest und -bibliothek, Z je Durchgang, Nachzeichnen, Platzhalter, Text auf Pfad, Drehachse,
  G-Code-Dialekte und Streaming für Marlin/Smoothieware (Simulator), Netzwerkverbindung, CSV-Datenlisten,
  LightBurn-Import (Ebenen, Formen, Gruppen, gemeinsame Punktlisten, Werkzeugebenen), xTool-Import (Creative
  Space und Studio: Drehung, Spiegelung, Stapelreihenfolge, Ebenen, Zeichenflächen, Hinweisfenster), Leistung je Objekt, EPS (mit
  Ghostscript, sonst übersprungen), Homographie und Entzerrung des Kamerabildes, Scan-Versatz (Interpolation, Verschiebung je Fahrtrichtung), Strichcodes (Umrisse, Prüfziffern, Zeichensatzwahl, QR-Code wird mit einem unabhängigen Decoder (`rqrr`, nur Test) wieder gelesen, auch invertiert), Übersetzung (Vorlagen, verschachtelte
  Meldungen, Vollständigkeit der englischen Tabelle). Zusätzlich
  prüft ein abschaltbarer Test echte LightBurn-Projekte aus einem Ordner (`VL_LBRN_DIR`), ein weiterer echte
  xTool-Projekte (`VL_XTOOL_DIR`: Lage und Größe jedes Objekts gegen die gespeicherten Maße).
- **Robustheit (`vl-testkit`, nur Test):** Für jedes Dateiformat (SVG, DXF, PDF, HPGL, Gerber, Excellon, STL/OBJ,
  LightBurn, xTool (`.xcs`, `.xs` gepackt und ungepackt), CSV, Bilder, Projekt, Materialbibliothek, G-Code, GRBL-Einstellungen) und für Antworten der Steuerung
  werden kleine gültige Beispiele nach festem Zufallsmuster je rund 500-mal verändert: abgeschnitten, Bytes verfälscht,
  Zahlen durch Extremwerte (±1e308, NaN, ∞, 0, 4294967296 …) ersetzt, Abschnitte entfernt oder vervielfacht. Kein Fall
  darf abstürzen, länger als 5 s rechnen oder hängen; die unveränderten Beispiele müssen sich lesen lassen. Gefunden und
  behoben wurden so: Absturz der Flächenberechnung bei NaN/∞, ein sich selbst vielfach einfügender DXF-Block
  (Milliarden Kopien), Bögen mit Milliarden Umdrehungen, Gerber-Makro mit riesiger Eckenzahl, SVG mit riesigen
  Koordinaten, NaN-Leistung in LightBurn-Dateien, Projekte mit unsinnigen Ebenenwerten oder Objekten jenseits von 100 m
  (Füllschraffur mit Milliarden Zeilen) und eine winzige Stempel-Rampe (Milliarden Rasterzellen), siehe LF-07a.
  `VECTORLUME_ROBUST_TRACE=1` gibt jeden Fall vor dem Aufruf aus (für Abbrüche wie fehlenden Speicher).
- **Oberflächentests ohne Bildschirm (`egui_kittest`, nur Test):** die App läuft unsichtbar mit eigenem, geleertem
  Einstellungsordner; Knöpfe werden über ihre Beschriftung bedient (Ecken abrunden, Menü *Anordnen*, Andocken und
  Zerschneiden, Bildanpassung). `cargo test -p vectorlume -- --ignored` rendert zusätzlich alle Dialoge, Menüs und
  Werkzeugleisten nach `target/ui-bilder` zur Sichtprüfung – auch bei gesperrtem Bildschirm.
- **Zufallsbedienung („Affentest“, `monkey_clicks_1…3`):** je 1500 Schritte mit festem Startwert – Klicks auf
  zufällige Knöpfe, Menüeinträge, Kästchen, Reiter und Auswahllisten, Tastenkürzel (Rückgängig, Löschen, Gruppieren …),
  Ziehen und Rechtsklicks auf der Arbeitsfläche – mit Beispielobjekten (offen, geschlossen, Gruppe, Bild) und
  verbundenem Simulator. Kein Schritt darf abstürzen; bei einem Absturz nennt der Test die letzten Schritte.
  `VL_MONKEY_SEEDS=10..40 cargo test -p vectorlume monkey_many -- --ignored` sucht länger (bisher 66 000 Schritte
  ohne Befund). Damit Tests nie etwas außerhalb des Programms auslösen, laufen Dateiauswahl, Explorer und Editor
  über `app/src/system.rs` (im Test: abgebrochen bzw. nichts gestartet), die Kamera öffnet sich im Test nicht und
  Verbindungen sind dort nur zum Simulator oder zu lokalen Testservern möglich – auch bei angeschlossenem Laser.
- **End-to-End:** Ein Job mit Schnitt, Kreuzschraffur und Graustufenbild sowie die Rahmenfahrt werden zeilenweise durch
  den Simulator gestreamt – jede Zeile muss mit `ok` bestätigt werden.
- **Oberfläche:** manuell bzw. per automatisierten Klicks geprüft (Zeichnen, Drehen, Text, Import, Vorschau, Job im
  Simulator starten und stoppen).
- **Leistung:** Ein abschaltbarer Messtest (`perf_many_shapes`, `--release -- --ignored --nocapture`) zeichnet 5000 Kreise:
  etwa 3 ms je Bild, alle ausgewählt etwa 8 ms (vorher 36 ms). Umrandungen werden exakt aus den Kurven berechnet
  (Endpunkte und Extremstellen, ohne Abflachen), Auswahlprüfungen laufen über Hash-Mengen statt Suche je Objekt.
  `perf_large_photo` (vl-cam) erzeugt den G-Code für ein 4000×4000-Pixel-Foto auf 400×400 mm mit 0,1 mm Zeilenabstand:
  Jarvis-Raster 9,5 Mio. Zeilen in etwa 1,8 s (anfangs 16 s), Graustufen 0,5 Mio. Zeilen in 0,5 s; Speicherspitze
  611 MB statt 967 MB. Die G-Code-Ausgabe schreibt Zahlen direkt in die Zeile, ohne Zwischen-Strings, und legt alle
  Zeilen in einem **kompakten Zeilenpuffer** ab (ein Text plus Zeilenenden statt einer Speicheranforderung je Zeile).
  Der Gerätetreiber arbeitet diesen Puffer beim Senden direkt ab, statt Millionen Einzelzeilen in seine Warteschlange
  zu kopieren; „G-Code speichern“ schreibt den Text ohne Kopie.
- **Statische Prüfung:** `cargo clippy --workspace --all-targets` ohne Warnungen, `cargo fmt`.
- **Hardware-Test (durch den Auftraggeber):** zuerst Rahmen ohne Leistung, dann ein kleiner Testjob mit 5–10 % Leistung.

Befehle:
```
cargo test --workspace
cargo clippy --workspace --all-targets
cargo build --release
```

## 9. Abhängigkeiten und Lizenzen

Alle Abhängigkeiten sind freizügig lizenziert (MIT, Apache-2.0, BSD, Zlib, ISC, Unicode); Pakete mit GPL/LGPL-Option
werden unter ihrer MIT/Apache-Alternative genutzt. `serialport` (und `option-ext` über `dirs`) stehen unter MPL-2.0
(Änderungen an deren Dateien wären offenzulegen, die eigene Software nicht). `mozjpeg` (JPEG-Dekoder der Kamera) steht
unter der IJG-Lizenz: In der Dokumentation einer Weitergabe ist zu vermerken „This software is based in part on the work
of the Independent JPEG Group“. Die eingebauten Ersatzschriften von egui stehen unter OFL-1.1 bzw. der Ubuntu Font
Licence (Weitergabe mit Software erlaubt). Damit bleiben Veröffentlichung als Open Source und Verkauf möglich.

**Weitergabe:** `tools\package.ps1` erzeugt das Setup (Inno Setup 6, Benutzerinstallation ohne Adminrechte, gleicher
Ordner und gleiche Dateitypen wie `install.ps1`, Deinstallation über *Apps*, Assistent deutsch/englisch) und ein portables
ZIP. Beide enthalten die Nutzungsbedingungen `LICENSE.txt` (aus `LICENSE`: alle Rechte vorbehalten, kostenlose Nutzung
der veröffentlichten Versionen, Haftung nach §§ 521 ff. BGB, Lasersicherheit; im Setup als Lizenzseite, im Info-Dialog
verlinkt) und `THIRD-PARTY-LICENSES.html` mit den Lizenztexten aller mitgelieferten Bibliotheken (cargo-about;
`tools\about.toml` listet die zulässigen Lizenzen – eine neue, nicht aufgeführte Lizenz bricht die Paketierung ab).
Der Info-Dialog verlinkt die Datei. Inno Setup darf auch für kommerzielle Software verwendet werden. Code-Signatur ⏳
(ohne Zertifikat warnt SmartScreen).

| Paket | Zweck | Lizenz |
|---|---|---|
| eframe/egui 0.36 | Oberfläche | MIT/Apache-2.0 |
| egui-phosphor 0.14 | Icons | MIT/Apache-2.0 |
| usvg 0.48 | SVG | Apache-2.0/MIT |
| dxf 0.6 | DXF | MIT |
| lopdf 0.46 | PDF/AI-Import | MIT |
| i_overlay 9.1 | Boolesche Operationen, Versatz | MIT/Apache-2.0 |
| winresource 0.1 | Programmsymbol (Build) | MIT |
| image 0.25 | Bilder | MIT/Apache-2.0 |
| serialport 4.10 | USB/seriell | MPL-2.0 |
| windows-sys 0.61 | Zeitgrenzen, Standby-Sperre | MIT/Apache-2.0 |
| rfd 0.17 | Dateidialoge | MIT |
| fontdb 0.24, ttf-parser 0.25 | Schriften | MIT, MIT/Apache-2.0 |
| qrcode 0.14, datamatrix 0.3, barcoders 2 | QR-, Data-Matrix- und Strichcodes | MIT/Apache-2.0 |
| serde, serde_json, base64, dirs, log | Infrastruktur | MIT/Apache-2.0 |
| roxmltree | XML lesen (LightBurn-Projekte) | MIT/Apache-2.0 |
| svgtypes 0.16, flate2 1 | Pfade und ZIP-Archive (xTool-Projekte) | MIT/Apache-2.0 |
| sys-locale 0.3 | Systemsprache beim ersten Start | MIT/Apache-2.0 |
| nokhwa 0.10 | Kamera (Media Foundation unter Windows) | Apache-2.0 |
| mozjpeg 0.10 (über nokhwa) | JPEG-Bilder der Kamera | IJG, Zlib, BSD-3-Clause |

## 10. Weiteres Vorgehen

Fehlende Funktionen im Vergleich zu anderer Laser-Software, nach Nutzen sortiert: [Vergleich](Vergleich.md).

| Phase | Inhalt |
|---|---|
| 1 ✅ | Nutzbare Version für GRBL/SF-A9 (dieses Dokument) |
| 2 ✅ | Knotenbearbeitung, Boolesche Operationen, Offset/Offset-Füllen, Arrays, Laschen, Materialbibliothek, Testmuster-Generator, Autosicherung, Objektfang, PDF-Import |
| 3 🟡 | Bild nachzeichnen ✅, Text auf Pfad/variabler Text ✅, Rotary ✅, Kamera ✅, Marlin/Smoothieware ✅ (experimentell), danach Ruida und Galvo (Hardware-Tester nötig) |
| 4 🟡 | Eigene Verbesserungen (u. a. Leistung je Objekt, LightBurn- und xTool-Import, Scan-Versatz, Strichcodes, Gerätekatalog mit Pflicht-Einrichtung, Umkehrspiel-Ausgleich ✅), Installer (Benutzerinstallation mit Verknüpfungen und Dateitypen `.vlume`/„Öffnen mit“ für `.lbrn2`, `.xcs`, `.xs` ✅, Setup-Paket ✅, Code-Signatur ⏳), mehrsprachige Oberfläche (Deutsch/Englisch ✅), Veröffentlichung |
