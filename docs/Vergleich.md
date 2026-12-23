# Funktionsvergleich mit gängiger Laser-Software

Stand 23.12.2026, VectorLume 0.21.0. Verglichen wurden veröffentlichte Dokumentationen, nicht die Programme selbst.
Die genannten Namen sind Marken ihrer Inhaber und dienen nur der Beschreibung.

Quellen: LightBurn-Dokumentation 2.0/2.1 (docs.lightburnsoftware.com, Inhaltsverzeichnis, Move Window, Release Notes),
LaserGRBL (lasergrbl.com/features), MeerK40t (README und Übersichten Dritter), xTool Studio (Berichte Dritter von 2026,
daher weniger sicher). „?“ heißt: in den Quellen nicht gefunden, also nicht geprüft.

| Funktion | VectorLume | LightBurn | LaserGRBL | MeerK40t | xTool Studio |
|---|---|---|---|---|---|
| Zeichnen, Knoten, Boolesche Operationen, Versatz | ✅ | ✅ | – | ? | ? |
| Ebenen mit Linie/Füllen/Bild, Unterebenen | ✅ | ✅ | – | ✅ | ? |
| Bild gravieren, Dithering, Nachzeichnen | ✅ | ✅ | ✅ | ✅ | ✅ |
| Verschachteln | ✅ | ✅ | – | ? | ✅ |
| Kamera | ✅ | ✅ | – | ✅ | ✅ |
| Drehachse, Drucken & Schneiden | ✅ | ✅ | ? | ? | ? |
| Materialtest, Materialbibliothek | ✅ | ✅ | ? | ? | ✅ |
| Rückgängig-Verlauf, Tangentialkreise | ✅ | ✅ | – | ? | ? |
| Laserpunkt zum Einrichten | ✅ neu | ✅ (Fire) | ? | ? | ? |
| Job nach Abbruch fortsetzen | ✅ | ? | ? | ? | ? |
| Umkehrspiel messen und ausgleichen | ✅ | ? | ? | ? | ? |
| **Leistung/Tempo während des Jobs ändern** | ❌ | ? | ✅ | ? | ? |
| **Gespeicherte Positionen** | ❌ (Makros als Ersatz) | ✅ | Knöpfe | ? | ? |
| **Fahren, solange die Taste gedrückt ist** | ❌ (Schritte) | ✅ | ? | ? | ? |
| **Farbschema für Schutzbrillen** | ❌ | ? | ✅ | ? | ? |
| **Automatische Hilfslinien** | 🟡 Objektfang | ✅ | – | ? | ? |
| **Mehrere Bilder auf einmal nachzeichnen** | ❌ | ✅ | – | ? | ? |
| **16-Bit-Tiefenbilder** | ❌ (8 Bit) | ✅ | – | ? | ? |
| **Kamera mit AprilTags kalibrieren** | ❌ | ✅ (Labs) | – | ? | ? |
| **Ruida-, Galvo-, K40-Steuerungen** | ❌ | ✅ (Ruida, Galvo) | – | ✅ | nur eigene Geräte |

## Fehlendes, nach Nutzen für GRBL-Diodenlaser sortiert

| Nr. | Funktion | Warum | Aufwand |
|---|---|---|---|
| L-01 | Leistung und Tempo im laufenden Job ändern (GRBL-Echtzeitbefehle `0x90`–`0x9D`) | Schnitt geht nicht durch oder verbrennt: eingreifen, ohne abzubrechen | klein |
| L-02 | Farbschema für Schutzbrillen | Rot bzw. Blau sind durch die Brille kaum zu erkennen, gerade Warnungen | klein |
| L-03 | Gespeicherte Positionen | Parken, Material einlegen, Anschlag | klein |
| L-04 | Stufenloses Verfahren bei gedrückter Taste | schnelleres Einrichten | klein |
| L-05 | Automatische Hilfslinien beim Verschieben | bequemer ausrichten | mittel |
| L-06 | Mehrere Bilder auf einmal nachzeichnen | Serienarbeit | mittel |
| L-07 | 16-Bit-Tiefenbilder | feinere Reliefs | mittel |
| L-08 | Kamera mit Markern kalibrieren | genauere Ausrichtung | groß |
| L-09 | Ruida/Galvo/K40 | andere Gerätearten, nur mit Testgeräten machbar | groß |

## Prüfverfahren

VectorLume ist ein Windows-Programm mit eigener Grafikausgabe. Playwright steuert nur Webseiten und kann es nicht
bedienen. Den gleichen Zweck erfüllen die Oberflächentests in `app/src/ui_tests.rs` (egui_kittest): Sie bedienen Knöpfe,
Tasten und Maus der echten Oberfläche gegen den eingebauten Lasersimulator, einschließlich zufälliger Klickfolgen.
