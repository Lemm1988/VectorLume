# Fehlerprotokoll

Gefundene Fehler mit Ursache, Beleg, Lösung und Test. Neueste zuerst. Jeder Eintrag gehört zu einem Commit und, wo
angegeben, zu einem GitHub-Issue.

## 0.21.0 (23.12.2026)

### F-01 Job bricht bei kurzem USB-Hänger ab (schwer)

- **Symptom:** Der Laser fällt mitten im Job aus, die Verbindung ist getrennt. An einem Tag zweimal aufgetreten.
- **Beleg:** In der Konsole steht genau zweimal `Schreibfehler: failed to write whole buffer`. Windows führte den
  USB-Anschluss in dieser Zeit durchgehend als angemeldet, Kabel und Laser waren also nicht getrennt.
- **Ursache:** `serialport` kennt nur eine Zeitgrenze für Lesen und Schreiben. Die 5 ms fürs Lesen galten unter Windows
  deshalb auch fürs Schreiben (`WriteTotalTimeoutConstant`). Danach meldet Windows „0 Bytes geschrieben“, `write_all`
  macht daraus einen Fehler, und der Treiber trennte die Verbindung.
- **Lösung:** getrennte Zeitgrenzen: Lesen 5 ms, Schreiben 10 s (`transport.rs`). Stockt die Leitung länger als 0,25 s,
  steht das in der Konsole. Gilt auch für Netzwerkverbindungen.
- **Test:** `short_stall_loses_nothing` stellt das alte und das neue Verhalten nach; `dead_connection_is_given_up`.
- **Offen:** Bestätigung am echten Laser über einen langen Job.

### F-02 Rechner geht während des Jobs in den Standby (schwer)

- **Symptom:** begünstigt F-01 und Stillstand im Job.
- **Beleg:** Kernel-Power-Ereignisse 506/507 am Tag der Ausfälle: Standby nach 3 min (Akku) bzw. 5 min (Netz) Leerlauf,
  mehrmals während der Laserzeit. Dass genau dieser Wechsel den Hänger auslöste, ist wahrscheinlich, aber nicht bewiesen.
- **Ursache:** Das Programm meldete Windows nicht, dass es arbeitet. Bei Notebooks mit „Modern Standby“ reicht schon das
  Abschalten des Bildschirms.
- **Lösung:** Standby und Bildschirmabschaltung sind gesperrt, solange ein Job läuft oder der Laserpunkt an ist
  (`power.rs`). Zuklappen und Ein/Aus-Taste kann ein Programm nicht verhindern.
- **Test:** `request_is_set_and_cleared` liest den Zustand aus Windows zurück.

### F-03 Bestätigung geht verloren, wenn die Steuerung eine Statusmeldung einstreut (mittel)

- **Beleg:** Die SF-A9 sendete `$22=1<Idle|MPos:0.000,0.000,0.000|FS:0,0>` in einer Zeile.
- **Folge:** Trifft es ein `ok`, wird es nicht erkannt; der Job wartet am Ende endlos. `$22` wurde falsch gelesen.
- **Lösung:** Eingestreute Meldungen werden herausgelöst und die Zeile wieder zusammengesetzt.
- **Test:** `embedded_status`, `status_inside_replies_loses_no_ok` (Simulator `$SIM=MIX`).

### F-04 Verlorene Bestätigung lässt den Job hängen (mittel)

- **Lösung:** Steht die Steuerung 3 s, obwohl Antworten ausstehen, ist alles ausgeführt: Der Job läuft mit Hinweis
  weiter. Bei relativen Koordinaten wird angehalten, weil die Position nicht mehr sicher ist. Bei Wartezeiten (`G4`)
  greift die Prüfung nicht.
- **Test:** `lost_replies_do_not_hang_the_job` (Simulator `$SIM=LOSE=<n>`).

### F-05 Falsches S-Max fällt nicht auf (mittel)

- **Folge:** Weicht `$30` der Steuerung vom S-Max im Profil ab, lasert der Job mit falscher Leistung.
- **Lösung:** Startsperre mit Angebot, den Wert der Steuerung zu übernehmen.
- **Test:** `wrong_power_scale_blocks_start`.

### F-06 Nach einem Ausfall fehlen die Meldungen (gering)

- **Lösung:** *Laser → Laser-Protokoll anzeigen*: `laser.log` im Einstellungsordner, höchstens zweimal 512 KB, nur lokal.
- **Test:** `log_is_appended_and_rotated`.
