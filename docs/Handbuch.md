# VectorLume – Handbuch

VectorLume ist ein Programm zum Gestalten und Lasern für Laser mit GRBL-, Marlin- oder Smoothieware-Steuerung – das sind fast alle Diodenlaser (z. B. Sculpfun, Ortur, Atomstack, xTool D1, Creality Falcon, Two Trees, Longer) und umgebaute CO₂-Laser. Du zeichnest oder importierst Formen, legst für jede Farbebene fest, wie gelasert wird, prüfst das Ergebnis in der Vorschau und schickst den Job direkt an den Laser.

> Sicherheit zuerst: Laserschutzbrille tragen, nie unbeaufsichtigt lasern, für Absaugung und Brandschutz sorgen und neue Einstellungen zuerst mit wenig Leistung an einem Reststück testen.

## Installation und erster Start

1. `VectorLume-Setup-<Version>.exe` ausführen. Adminrechte sind nicht nötig; entfernen lässt sich das Programm über *Einstellungen → Apps*.
2. VectorLume über die Verknüpfung auf dem Desktop oder im Startmenü starten. Beim ersten Start richtest du deinen Laser mit dem Assistenten **Gerät einrichten** ein – ohne eingerichtetes Gerät lässt sich weder verbinden noch G-Code speichern, denn erst das Gerät legt Arbeitsfläche, Nullpunkt und Leistungsbereich fest. Die vier Schritte:
   1. **Laser**: Modell aus dem Katalog wählen (nach Hersteller sortiert, mit Suche). Fehlt dein Modell, passt **GRBL-Laser** unter *Allgemein* für fast alle Diodenlaser. Unter *Nicht unterstützte Laser* steht, welche Steuerungen VectorLume nicht ansprechen kann (z. B. Ruida-CO₂-Laser, Galvo-Laser mit EZCAD, neuere xTool-Geräte mit eigenem Protokoll).
   2. **Verbindung**: Ist der Laser angeschlossen, liest VectorLume Arbeitsfläche (`$130`/`$131`) und S-Max (`$30`) direkt aus der Steuerung. Der Schritt lässt sich überspringen.
   3. **Steuerung & Fläche**: Steuerung, Breite und Höhe, Nullpunkt-Ecke, S-Max und Leistungsmodus (M4 dynamisch oder M3 konstant) prüfen.
   4. **Name** vergeben und fertigstellen.

   Mit **Später einrichten** kannst du zunächst nur entwerfen; der Assistent erscheint dann beim nächsten Start wieder. Weitere Geräte legst du über *Laser → Gerät einrichten…* an.
3. *Hilfe → Beispielprojekt laden* zeigt alle Bearbeitungsarten an einem Beispiel.

Die Sprache (Deutsch/Englisch), das Design (dunkel/hell) und die Einheit (mm/Zoll) stellst du unter *Ansicht* ein. `.vlume`-Projekte öffnen sich per Doppelklick; LightBurn-Projekte (`.lbrn2`) und xTool-Projekte (`.xcs`, `.xs`) öffnest du über *Datei → Öffnen*.

Ohne angeschlossenen Laser kannst du alles mit dem Anschluss **Simulator** ausprobieren.

## Den Laser verbinden

1. Den Laser per USB anschließen und einschalten. Windows meldet ihn als COM-Anschluss. Erscheint keiner, fehlt meist der USB-Treiber des Laserherstellers.
2. Rechts im Reiter **Laser** den Anschluss wählen und **Verbinden** klicken. In der **Konsole** siehst du, was die Steuerung meldet.
3. *Laser → Maschineneinstellungen…*: Mit **Werte vom Gerät** übernimmst du Arbeitsfläche und S-Max (`$30`) aus der Steuerung. Prüfe auch, an welcher Ecke der Nullpunkt liegt (bei den meisten Diodenlasern vorne links): Fährt der Rahmen gespiegelt, stimmt die Ecke nicht.
4. VectorLume prüft den Laser-Modus. Steht er aus (`$32=0`), bleibt der Laser bei Leerfahrten an. Mit einem Klick auf **$32=1 senden** schaltest du ihn dauerhaft ein.

Mehrere Laser verwaltest du in den Maschineneinstellungen als eigene Geräte; **Vorlage übernehmen…** setzt Steuerung, Arbeitsfläche und Nullpunkt eines Katalog-Geräts, ohne Name und gemessene Werte (Scan-Versatz, Umkehrspiel) zu verlieren. Netzwerk-Steuerungen (z. B. FluidNC) verbindest du über den Anschluss *Netzwerk*.

## Die Oberfläche

- **Menüleiste** oben: *Datei*, *Bearbeiten*, *Anordnen*, *Ansicht*, *Laser*, *Hilfe*.
- **Werkzeugleiste** links: Auswählen, Knoten bearbeiten, Trimmen, Laschen setzen, Rechteck, Ellipse, Linie, Vieleck, Stern, Text, QR-/Barcode und Messen.
- **Arbeitsfläche** in der Mitte: Mausrad zoomt; mit gedrückter mittlerer Maustaste oder Leertaste + Ziehen verschiebst du die Ansicht. Lineale und Raster zeigen Maschinenkoordinaten.
- **Rechte Seite**: oben die Reiter *Laser*, *Bewegen*, *Konsole* und *Bibliothek*, darunter die **Ebenen** mit ihren Einstellungen.
- **Statusleiste** unten: Mausposition, Objektanzahl, Zoom und Maschinenzustand; darunter die Farbleiste der Ebenen.

## Gestalten

Wähle ein Werkzeug und ziehe auf der Arbeitsfläche. Mit dem Auswahlwerkzeug (V) verschiebst, skalierst (Griffe an Ecken und Kanten) und drehst (Drehgriff, Umschalt = 15°-Schritte) du Formen. Ziehst du einen Rahmen von links nach rechts, werden vollständig umschlossene Formen gewählt, von rechts nach links alle berührten.

- **Objektfang** (*Ansicht → Objektfang*) rastet an Knoten, Mittelpunkten und Kanten ein; Alt gedrückt halten schaltet ihn kurz aus.
- **Maße eingeben**: Position und Größe der Auswahl stehen oben in der Werkzeugleiste und lassen sich direkt ändern.
- **Knoten bearbeiten** (N): Knoten und Kurvengriffe ziehen, Doppelklick fügt einen Knoten ein, Entf löscht ihn.
- **Trimmen**: Ein Klick entfernt ein Linienstück bis zu den nächsten Schnittpunkten.
- **Messen** (M): Abstand und Winkel zwischen zwei Punkten; die Linie dient auch als Achse für *An Linie spiegeln*.

## Text, QR- und Barcodes

Das Textwerkzeug (T) nutzt alle installierten Schriften sowie eingebaute Einlinienschriften, die sich besonders schnell gravieren lassen. Texte bleiben bearbeitbar. Einstellbar sind unter anderem Höhe, Zeichenabstand, Breite in Prozent und Großbuchstaben. Mit *Anordnen → Text auf Pfad…* läuft ein Text entlang einer Form.

**Variabler Text** setzt beim Lasern Werte ein: `{n}` für eine Seriennummer, `{datum}` und `{zeit}`, dazu Spalten aus einer CSV-Datenliste.

Das Werkzeug QR-/Barcode (Q) erzeugt QR-Codes, Data Matrix, Code 128/39, EAN-13/-8 und UPC-A, auf Wunsch invertiert für eloxiertes Aluminium.

## Ebenen und Bearbeitungsarten

Jede Form gehört zu einer der 30 Farbebenen. Klicke unten in der Farbleiste auf eine Farbe, um die Auswahl dorthin zu legen. Für jede Ebene stellst du ein:

- **Modus**: *Linie* (Kontur schneiden oder ritzen), *Füllen* (Fläche zeilenweise gravieren), *Versatz-Füllen* (Fläche in Bahnen entlang der Kontur) oder *Bild*.
- **Geschwindigkeit**, **Leistung max./min.** und **Durchgänge**.
- Bei *Linie*: Schnittbreite (Kerf-Ausgleich), Laschen, Überschnitt, Einlauf und Perforieren.
- Bei *Füllen*: Zeilenabstand, Winkel, Kreuzschraffur, Overscan und Winkelschritt je Durchgang.
- **Unterebenen**: dieselben Formen mehrfach bearbeiten, z. B. erst füllen, dann die Kontur schneiden.

Unter der Ebenenliste stellst du für die gewählte Ebene schnell Modus, Geschwindigkeit, Leistung und Durchgänge ein. **Alle Einstellungen** öffnest du mit einem **Rechts- oder Doppelklick auf die Ebene** (oder „Einstellungen…“) in einem eigenen Fenster; Änderungen wirken sofort, *Abbrechen* nimmt sie zurück. Ebenen lassen sich ausblenden, sperren und in ihrer Reihenfolge verschieben. Einzelnen Objekten kannst du eine eigene Leistung in Prozent der Ebenenleistung geben.

## Bilder gravieren

Importierte Fotos liegen auf einer Bild-Ebene. Wähle das Verfahren:

- *Schwellwert*, *Floyd-Steinberg*, *Jarvis-Judice-Ninke*, *Stucki*, *Atkinson*, *Burkes*, *Sierra* und *Geordnet*: Punkte an oder aus. Bei Holz und Leder sind Jarvis oder Stucki ein guter Anfang.
- *Graustufen*: Die Leistung folgt der Helligkeit.
- *Halbton* und *Linienraster*: grafische Raster mit einstellbarer Weite und Winkel.
- *Skizze*: betont Kanten wie eine Bleistiftzeichnung.
- *3D-Schichten*: Tiefe über mehrere Durchgänge.
- *Durchreichen*: das Bild unverändert lasern, wenn es schon fertig schwarz-weiß ist.

Helligkeit, Kontrast, Gamma, Entrauschen und Schärfen findest du in den Bildeinstellungen. *Anordnen → Bild mit Form zuschneiden* begrenzt ein Bild auf eine beliebige Form. *Bild nachzeichnen…* macht aus einem Bild Vektorformen, auch als Mittellinie. Die Umrisse werden aus den Grauwerten zwischen den Pixeln bestimmt, deshalb lohnt sich ein weiches, nicht zu kleines Bild. *Glätten* reicht von geraden Linien (0) bis zu runden Kurven (1), *Vereinfachen* legt fest, wie weit eine Kurve vom Bild abweichen darf, und Knicke über dem *Eckenwinkel* bleiben spitz. Nach *Übernehmen* ist jede Kontur ein eigenes Objekt, und jedes Teil des Bildes (z. B. ein Magnet oder Aufkleber mit seiner Schneidlinie) ist eine eigene Gruppe, die sich sofort einzeln verschieben lässt – auch wenn die Schneidlinie kleine Lücken hat oder das Nachbarteil fast berührt. Einzelne Formen bleiben einzeln. *Gruppierung lösen* trennt ein Teil weiter in seine Konturen.

**3D-Modelle** (STL, OBJ) importierst du wie Bilder. Wähle im Dialog die Ansicht, die Breite und die Auflösung. VectorLume legt daraus ein Tiefenbild an: Hohe Stellen werden hell, tiefe dunkel. Mit dem Bildmodus *Graustufen* oder *3D-Schichten* wird daraus ein Relief. *Invertieren* kehrt das um, z. B. für Stempel und Gussformen.

## Anordnen und Bearbeiten

Im Menü *Anordnen* findest du:

- **Gruppieren**, **Zerlegen** und **Automatisch gruppieren**. Letzteres fasst Teile mit ihren Löchern zusammen, z. B. nach einem DXF-Import. Gruppen sind unabhängig von Ebenen: Eine Gruppe darf z. B. den Schneid-Umriss und die Gravur eines Teils enthalten, jedes Objekt behält seine Ebene.
- **Ausrichten**, **Verteilen**, **Gleiche Größe**, **Reihenfolge**, **Andocken**, **Spiegeln** und **Drehen**.
- **Auf Arbeitsfläche zentrieren** und **An Arbeitsfläche schieben** (Ecken, Kantenmitten, Mitte).
- **Boolesche Operationen**, **Verschweißen** und **Versatz**.
- **Bereinigen**: offene Pfade verbinden und doppelte Linien löschen.
- **Formen vereinfachen**, **Ecken abrunden**, **Schlitze anpassen**, **Verzerren** und **Schablonenstege**.
- **Verschachteln**: Teile platzsparend auf die Arbeitsfläche oder ein Reststück legen.
- **Reihen-Kopien**: als Raster, im Kreis oder entlang eines Pfades.

*Bearbeiten → Bearbeitungsverlauf…* listet die letzten 200 Schritte mit ihrer Änderung (z. B. „Verschoben: Kreis“ oder „Ebene gewechselt: 3 Objekte“). Ein Klick auf einen Eintrag stellt diesen Stand wieder her. Spätere Schritte bleiben in der Liste, bis du etwas Neues änderst.

## Generatoren

Unter *Anordnen → Generatoren*:

- **Box-Generator**: Kisten mit Fingerzinken aus Maßen, Materialstärke und Zinkenbreite.
- **Biegescharnier**: versetzte Schnitte, die Holz biegsam machen. Zuerst die Fläche als Form auswählen.
- **Puzzle**: Puzzleschnitte, z. B. über einem gravierten Foto. Ist beim Öffnen etwas ausgewählt, übernimmt das Puzzle dessen Lage und Größe.
- **Zahnräder**: Evolventen-Zahnräder nach Modul und Zähnezahl, auf Wunsch mit passendem Gegenrad. Der Achsabstand wird angezeigt.
- **Tangentialkreise**: Wähle drei Kreise aus. VectorLume zeigt alle Kreise, die alle drei berühren, als helle Vorschläge (bis zu acht). Ein Klick übernimmt einen, mit Umschalt mehrere, Esc beendet.
- **Schnittbreite ermitteln**: Testkamm schneiden, messen, Ergebnis auf die Ebene übernehmen (siehe unten).

## Material einstellen

**Materialtest** (*Laser → Materialtest…*): ein beschriftetes Raster aus Feldern mit gestaffelten Werten, z. B. Leistung × Geschwindigkeit. Das beste Feld speicherst du direkt in der **Materialbibliothek** und wendest es später auf jede Ebene an.

**Schnittbreite ermitteln** (*Anordnen → Generatoren*): Für passgenaue Teile, etwa Boxen mit Zinken, braucht die Schneid-Ebene die Schnittbreite des Lasers.

1. Testkamm erzeugen und mit den späteren Schneidwerten schneiden.
2. Streifen herausnehmen, dicht zusammenschieben und quer messen (oder den Spalt im Rahmen messen).
3. Messwert eingeben und **Auf Ebene … übernehmen** klicken.

**Umkehrspiel messen** (*Laser → Umkehrspiel messen…*): Riemen und Spindeln haben etwas Spiel. Wechselt eine Achse die Richtung, bleibt der Kopf um diesen Betrag zurück – Schlitze werden dann je nach Lage breiter oder schmaler als gezeichnet, Kreise unrund. VectorLume gleicht das aus, indem es an jedem Umkehrpunkt einer Kontur das Spiel zusätzlich fährt (Laser bleibt an, die Linie wird nicht unterbrochen).

1. Das Muster mit wenig Leistung lasern (je ein Nonius für X und Y, wie beim Messschieber).
2. Je Achse die Stelle suchen, an der sich ein oberer und ein unterer Strich genau decken. Die Striche von der langen Mitte bis dorthin zählen und die Seite („+“ oder „−“ neben dem Muster) wählen. Jeder Strich entspricht 0,05 mm.
3. **Übernehmen** klicken und das Muster zur Kontrolle noch einmal lasern: Jetzt decken sich die Mittelstriche.

Die Werte stehen auch in den Maschineneinstellungen unter *Umkehrspiel* (0 = kein Ausgleich).

**Maßgenau schneiden – Checkliste:** VectorLume gibt die Zeichnung auf 1 µm genau als G-Code aus (das prüfen automatische Tests für jede Drehung und jede Nullpunkt-Ecke). Weicht das geschnittene Teil ab, liegt es an der Mechanik und am Laserstrahl:

- **Schnittbreite**: Der Strahl brennt auf beiden Seiten der Linie Material weg. Ohne Ausgleich wird ein 3,8 mm breiter Schlitz um die Schnittbreite breiter (bei Sperrholz oft 0,1–0,3 mm). Schnittbreite ermitteln und auf der Schneid-Ebene eintragen.
- **Geschwindigkeit**: Langsames Schneiden mit voller Leistung verbreitert den Schnitt deutlich. Lieber die Werte aus der Parametertabelle des Herstellers bzw. einen Materialtest verwenden und dieselben Werte für die Schnittbreiten-Messung nehmen.
- **Umkehrspiel** messen und ausgleichen (siehe oben).
- **Innen vor außen schneiden** eingeschaltet lassen (Job-Einstellungen): Sonst kann ein Teil herausfallen oder verrutschen, bevor seine Löcher geschnitten sind. VectorLume weist beim Start darauf hin.
- **Fokus** und eine plane Auflage prüfen; Riemen gleichmäßig spannen.
- In den Feldern X/Y/B/H zeigt VectorLume Maße auf 0,001 mm. Das bloße Anklicken eines Feldes verändert die Form nicht.

## Lasern

1. **Vorschau** (Alt+P): zeigt den fertigen Job mit Laufzeit, Leerfahrten und Abspielregler.
2. **Rahmen fahren**: Der Laser fährt das umgebende Rechteck ab (Laser aus), damit du die Lage auf dem Material prüfen kannst. *Umriss-Rahmen* fährt die Hülle der Formen ab. Mit dem Schalter daneben (Wiederholen-Symbol) läuft der Rahmen immer wieder, bis du „Stopp“ drückst oder den Schalter ausschaltest – so kannst du das Material verschieben, während der Laser den Umriss zeigt.
3. **Job starten**. Pause und Stopp sind jederzeit möglich; Stopp schaltet den Laser sofort aus.

**Laserpunkt zum Einrichten** (Reiter **Bewegen**): schaltet den Laser mit 0,5 % dauerhaft ein, damit du durch die Schutzbrille genau siehst, wo er auftrifft. Fahre ihn mit den Pfeilknöpfen, den Pfeiltasten (Umschalt = 10-fache Schrittweite), per Klick auf die Arbeitsfläche oder mit *Motiv anfahren* an Ecken und Mitte des Motivs. **Esc** schaltet aus, auch mitten in der Fahrt. Er geht außerdem von selbst aus: nach zwei Minuten ohne Bewegung, wenn das Fenster minimiert ist oder hängt und bei jedem anderen Befehl. Ist der Punkt nicht zu sehen, erhöhe die Leistung in kleinen Schritten (höchstens 2 %). Auch der schwache Strahl schadet den Augen: Schutzbrille tragen. Reißt die USB-Verbindung ab, kann der Punkt weiterleuchten – dann am Laser ausschalten.

Während eines Jobs hält VectorLume Windows wach. Den Deckel nicht zuklappen, das kann kein Programm verhindern.

**Start von** legt fest, wohin der Job kommt:

- *Absolute Koordinaten*: wie auf der Arbeitsfläche gezeichnet.
- *Benutzer-Ursprung*: relativ zu einem gespeicherten Punkt.
- *Aktuelle Position*: relativ zur Position des Laserkopfs.

Mit dem **Ursprung** (9 Ankerpunkte) bestimmst du, welche Ecke des Jobs auf diesem Punkt liegt. Im Reiter **Bewegen** fährst du den Kopf von Hand; mit **Laser per Klick verfahren** fährt jeder Klick auf die Arbeitsfläche den (ausgeschalteten) Laser an diese Stelle, Esc beendet. Einzeln geht das auch per Rechtsklick auf die Arbeitsfläche → *Laser hierher fahren*. **Laser zur Auswahl fahren** und **Mittelpunkt finden** helfen beim Ausrichten auf vorhandenen Werkstücken.

Unter den Job-Einstellungen findest du außerdem: Schnittreihenfolge optimieren, innen vor außen schneiden, an Ecken beginnen und überlappende Linien entfernen (gemeinsame Kanten nur einmal schneiden). Startet der Job nicht mit *Absoluten Koordinaten*, sondern am *Benutzer-Ursprung* oder an der *aktuellen Position*, zeigt ein grün gestrichelter Rahmen auf der Arbeitsfläche, wo tatsächlich gelasert wird. Für Vorlagen mit festen Positionen (z. B. eine Halterung für Stifte) immer *Absolute Koordinaten* verwenden. Willst du die Reihenfolge selbst bestimmen, wähle *Anordnen → Schnittreihenfolge per Klick…* und klicke die Formen nacheinander an; die Nummern zeigen die Reihenfolge innerhalb jeder Ebene. Eingabe übernimmt sie und schaltet die Optimierung aus, Esc bricht ab.

**Am Rand der Arbeitsfläche:** Beim Gravieren fährt der Kopf an jeder Zeile etwas über das Motiv hinaus (Anlauf bzw. Overscan) – das ist normal und nötig, damit er beim Brennen schon seine Geschwindigkeit hat. Liegt das Motiv direkt am Rand, würde der Anlauf aber über den Rahmen reichen und der Kopf gegen den Endschalter fahren. VectorLume kürzt den Anlauf deshalb genau dort, wo er hinausreicht, und sagt es dir als Hinweis (die Kante kann dort etwas dunkler werden; mit etwas Abstand zum Rand bleibt der volle Anlauf). Liegt das Motiv selbst außerhalb, nennt die Warnung vor dem Start Seite und Strecke und weist deutlich darauf hin, dass der Kopf gegen den Rahmen fahren kann – dann nur starten, wenn sicher nichts klemmt, besser das Motiv verschieben.

**Job fortsetzen:** Bricht ein Job ab (Endschalter, Stopp, getrennte Verbindung), lass das Werkstück liegen, mach eine Referenzfahrt und wähle *Laser → Job fortsetzen…* (nach einem Abbruch auch als Knopf unter „Job starten“). VectorLume schlägt die Stelle kurz vor dem Abbruch vor und markiert auf der Arbeitsfläche grün, wo es weitergeht. Mit dem Regler, den Pfeilen oder dem Feld *Y (erste Linie)* verschiebst du die Stelle – nach einem Neustart des Programms gibst du einfach die Y-Lage ein, an der die Gravur aufhört. *Laser dorthin fahren* zeigt die Stelle am Werkstück. Fortgesetzt wird immer am Anfang einer Linie oder Füllzeile, mit ausgeschaltetem Laser bei der Anfahrt. Im Zweifel etwas früher ansetzen: eine doppelt gelaserte Zeile fällt weniger auf als ein freier Streifen.

Fertige G-Code-Dateien anderer Programme sendest du mit *Laser → G-Code-Datei senden…*; eigene Jobs speicherst du mit *Datei → G-Code speichern…*.

## Kamera, Drucken & Schneiden, Drehachse

- **Kamera** (*Laser → Kamera…*): Eine Webcam, eine Netzwerkkamera oder ein Foto der Arbeitsfläche wird über vier Passpunkte entzerrt und unter den Entwurf gelegt. Für eine Netzwerkkamera (z. B. ESP32-CAM) wählst du „Netzwerkkamera (URL)“ und trägst die Bild-Adresse ein, etwa `http://192.168.1.50/capture`.
- **Drucken & Schneiden**: Den Entwurf über zwei mitgedruckte Passermarken genau auf bedrucktes Material ausrichten.
- **Drehachse**: Rollen oder Futter für Gläser und Becher, angeschlossen statt des Y-Motors oder als A-Achse.

## GRBL-Parameter

*Laser → GRBL-Parameter…* zeigt alle Einstellungen der Steuerung (`$$`) mit Beschreibung, zum Beispiel Verfahrweg (`$130`, `$131`), Höchstgeschwindigkeit und Beschleunigung.

1. Vor jeder Änderung mit **Sichern…** eine Sicherung als Textdatei anlegen.
2. Geänderte Werte sind blau, ungültige rot umrandet.
3. **Schreiben** sendet nur die geänderten Werte und liest danach neu ein.

**Laden…** übernimmt eine Sicherung, die du anschließend schreibst.

> Falsche Werte, z. B. bei den Schritten je mm, lassen die Maschine falsch oder gegen den Anschlag fahren. Im Zweifel nichts ändern.

## Dateien

- **Öffnen und Importieren**: VectorLume-Projekte (`.vlume`), LightBurn-Projekte (`.lbrn2`), xTool-Projekte (`.xcs` aus Creative Space, `.xs` aus Studio), SVG, DXF, PDF/AI, EPS (mit installiertem Ghostscript), HPGL/PLT sowie Bilder (PNG, JPG, BMP, GIF, WEBP, TIFF). Dateien lassen sich auch einfach auf das Fenster ziehen.
- **xTool-Projekte**: Übernommen werden Formen, Texte (als Umrisse), Bilder, Gruppen und die Ebenen mit ihrer Bearbeitungsart (Schneiden, Gravieren, Füllen, Bild) – mit genauer Lage, Drehung und Spiegelung. **Leistung und Geschwindigkeit werden nicht übernommen**, weil jeder Laser andere Werte braucht: Nach dem Öffnen zeigt ein Fenster die angelegten Ebenen; stelle vor dem Lasern für jede Ebene Leistung und Geschwindigkeit passend zu deinem Laser und Material ein (am besten mit einem Materialtest). Hat das Projekt mehrere Zeichenflächen, liegen sie nebeneinander; Bildfilter und Masken aus xTool werden nicht übernommen.
- **Leiterplatten**: Gerber-Dateien (Kupfer, Lötstopp, Bestückungsdruck) werden zu gefüllten Flächen, der Platinenumriss zur Schneidlinie. Excellon-Bohrdateien liefern die Bohrungen als Kreise. Importierst du mehrere Dateien desselben Boards nacheinander, liegen sie deckungsgleich übereinander. Die Unterseite musst du zum Lasern selbst spiegeln.
- **Exportieren**: G-Code, SVG, DXF und PDF (1:1 zum Drucken).
- **Autosicherung**: Ungespeicherte Arbeit wird regelmäßig gesichert und nach einem Absturz beim nächsten Start angeboten.

## Tastenkürzel

- Strg+N neu, Strg+O öffnen, Strg+S speichern, Strg+Umschalt+S speichern unter
- Strg+I importieren, Strg+E G-Code speichern
- Strg+Z rückgängig, Strg+Y wiederholen
- Strg+C, Strg+X, Strg+V kopieren, ausschneiden, einfügen; Strg+D duplizieren
- Strg+A alles auswählen, Entf löschen
- Strg+G gruppieren, Strg+Umschalt+G Gruppierung lösen
- Bild↑/Bild↓ Reihenfolge ändern (mit Strg ganz nach vorne/hinten)
- Pfeiltasten verschieben um 1 mm, mit Umschalt um 10 mm
- F oder Strg+0 Arbeitsfläche einpassen; Alt+P Vorschau; F1 dieses Handbuch
- Werkzeuge: V Auswählen, R Rechteck, E Ellipse, L Linie, T Text, Q QR-/Barcode, N Knoten, M Messen

Das ist die Standardbelegung. Unter *Bearbeiten → Tastenkürzel…* änderst du sie: „Ändern“ klicken und die neue Kombination drücken. Ist sie schon vergeben, wird sie beim anderen Befehl entfernt. Auch Befehle ohne Kürzel – etwa Spiegeln, 90° drehen oder Verschweißen – lassen sich dort belegen. Menüs und Hinweise zeigen immer die aktuelle Belegung.

## Probleme lösen

**Der Laser ist mitten im Job ausgefallen:** *Laser → Laser-Protokoll anzeigen* zeigt mit Uhrzeit, was passiert ist. Danach verbinden, Referenzfahrt machen und *Job fortsetzen…* wählen.

- **Kein Anschluss in der Liste**: USB-Kabel und Treiber prüfen; manche Kabel laden nur und übertragen keine Daten.
- **Der Laser brennt Linien zwischen den Formen**: Der Laser-Modus ist aus. `$32=1` senden (VectorLume bietet das beim Verbinden an).
- **Alarm nach dem Einschalten**: Referenzfahrt ausführen oder die Sperre in der Konsole mit `$X` lösen.
- **Alarm 1 oder 2 während des Jobs** (Endschalter bzw. Arbeitsbereich überschritten): Der Job wird abgebrochen und VectorLume setzt die Steuerung zurück; ein Fenster erklärt, was passiert ist. Prüfen, dass nichts den Kopf blockiert, Referenzfahrt ausführen (nur Entsperren reicht nicht) und mit *Laser → Job fortsetzen…* ab der Abbruchstelle weiterlasern. Prüfen, ob der Job ganz auf der Arbeitsfläche liegt (Vorschau, Rahmen).
- **„Die Steuerung hat während … neu gestartet“**: Die Steuerung ist mitten im Job neu angelaufen, meist wegen eines Spannungseinbruchs (Netzteil, Wackelkontakt, gleichzeitig startende Pumpe) oder einer USB-Störung. VectorLume schickt dann nichts mehr weiter, weil Laser-Modus und Position verloren sind. Referenzfahrt ausführen und den Job neu starten.
- **„Die Steuerung antwortet seit … nicht mehr“**: USB-Kabel und Stromversorgung des Lasers prüfen. Bricht die Verbindung bei langen Jobs ab, im Geräte-Manager beim USB-Anschluss (bzw. „USB-Root-Hub“) unter *Energieverwaltung* „Computer kann das Gerät ausschalten“ abwählen und ein kürzeres, besser geschirmtes Kabel verwenden.
- **„Die Steuerung sendet unverständliche Zeichen“**: Die Baudrate in den Maschineneinstellungen passt nicht zur Steuerung. GRBL-Diodenlaser verwenden fast immer 115200.
- **„Datei vermutlich beschädigt“ beim Import**: Die Datei enthält unsinnige Werte (z. B. riesige Koordinaten). Im Ursprungsprogramm neu speichern, am besten als SVG oder PDF.
- **„… reicht über 100 m hinaus“ beim Start**: Ein Objekt hat unsinnige Koordinaten (meist aus einer beschädigten Datei). Das genannte Objekt löschen oder neu importieren.
- **Der Job liegt an der falschen Stelle**: Nullpunkt-Ecke in den Maschineneinstellungen und *Start von* prüfen; vor dem Start den Rahmen fahren.
- **Gravur zu dunkel oder zu hell**: Materialtest machen; bei Bildern Zeilenabstand (dpi) und Bildeinstellungen anpassen.
- **Teile fallen nicht heraus**: Durchgänge oder Leistung erhöhen, Fokus prüfen, Laschen entfernen.
- **Schlitze oder Löcher haben nicht das gezeichnete Maß** (z. B. mal 4,1, mal 4,3 statt 3,8 mm): Schnittbreite ermitteln und eintragen, Umkehrspiel messen und „Innen vor außen schneiden“ einschalten – siehe *Material einstellen → Maßgenau schneiden*.
- **„Kein Laser eingerichtet“**: *Laser → Gerät einrichten…* aufrufen oder ein Gerät aus einer `.vldevice`-Datei importieren.
- **Programmfehler**: VectorLume schreibt einen Fehlerbericht (`crash.log` im Einstellungsordner) und zeigt ihn beim nächsten Start an. Bitte bei Fehlermeldungen mitschicken.

## Nutzungsbedingungen

VectorLume ist Freeware: Die veröffentlichten Programmversionen dürfen kostenlos privat und gewerblich genutzt werden, alle übrigen Rechte bleiben vorbehalten. Die vollständigen Nutzungsbedingungen mit Haftungsregelung und Hinweisen zur Lasersicherheit zeigt das Setup bei der Installation; danach liegen sie als `LICENSE.txt` im Programmordner (*Hilfe → Über VectorLume → Nutzungsbedingungen anzeigen*).

## Marken

LightBurn ist eine Marke der LightBurn Software, LLC. VectorLume ist ein eigenständiges Programm und steht in keiner Verbindung zu LightBurn Software; der Name dient nur dazu, das Dateiformat (.lbrn2) zu benennen, damit eigene Projekte weiterverwendet werden können. Das Gleiche gilt für xTool, xTool Creative Space und xTool Studio (Marken ihres Inhabers); VectorLume steht in keiner Verbindung zu diesen Firmen und liest nur die Dateiformate (.xcs, .xs).
