//! Laserpunkt zum Einrichten: Der Laser leuchtet mit sehr kleiner Leistung (Standard 0,5 %) dauerhaft und lässt sich
//! dabei verfahren, damit man durch die Schutzbrille genau sieht, wo der Strahl auf das Werkstück trifft.
//!
//! Sicherheit: Leistung hart begrenzt, Warnhinweis beim ersten Einschalten je Sitzung, Esc schaltet immer aus. Die
//! Abschaltung nach Zeit und bei fehlendem Lebenszeichen überwacht der Treiber (`vl_device::driver`), damit sie auch
//! bei hängender Oberfläche greift; jeder andere Befehl schaltet den Punkt dort ebenfalls aus.

use crate::app::{Modal, ToastKind, VectorLumeApp};
use crate::i18n::{tr, trs};
use crate::theme;
use egui::{Button, Color32, DragValue, Frame, Margin, RichText, Ui, vec2};
use egui_phosphor::regular as icon;
use std::time::{Duration, Instant};
use vl_cam::Anchor;
use vl_cam::gcode::fmt_mm;
use vl_core::{Point, Rect};
use vl_device::{Command, MachineState};

pub const DEFAULT_POWER: f64 = 0.5;
pub const MIN_POWER: f64 = 0.1;
/// Mehr braucht es zum Sehen nicht; darüber markiert ein starker Diodenlaser im Stand bereits Holz und Papier.
pub const MAX_POWER: f64 = 2.0;
const KEEP_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Aim {
    /// Von der Steuerung bestätigt an.
    pub on: bool,
    /// Eingeschaltet, Bestätigung steht aus.
    pub pending: bool,
    /// Ziel der letzten Bewegung (Maschinenkoordinaten). Schritte zählen ab hier und nicht ab der gemeldeten Position:
    /// die hinkt während der Fahrt hinterher, und Rundungen würden sich aufsummieren.
    pub target: Option<Point>,
    /// Einschalten bzw. letzte Bewegung, für die Restzeit.
    since: Option<Instant>,
    last_keep: Option<Instant>,
    /// Warnhinweis in dieser Sitzung bestätigt.
    pub acknowledged: bool,
}

impl Aim {
    pub fn active(&self) -> bool {
        self.on || self.pending
    }

    fn dark(&mut self) {
        *self = Self { acknowledged: self.acknowledged, ..Self::default() };
    }

    fn remaining(&self) -> Duration {
        vl_device::AIM_TIMEOUT.saturating_sub(self.since.map_or(Duration::ZERO, |t| t.elapsed()))
    }
}

/// S-Wert für `percent` Leistung, auf den zulässigen Bereich begrenzt.
pub fn s_value(percent: f64, s_max: f64) -> u32 {
    let p = if percent.is_finite() { percent.clamp(MIN_POWER, MAX_POWER) } else { MIN_POWER };
    (p / 100.0 * s_max.max(1.0)).round().max(1.0) as u32
}

impl VectorLumeApp {
    fn aim_s(&self) -> u32 {
        // Was die Steuerung als Höchstwert meldet, zählt: ein falsches S-Max im Profil ergäbe sonst zu viel Leistung.
        let s_max = self.machine.setting_f64(30).filter(|v| *v > 0.0).unwrap_or(self.settings.profile.s_max);
        s_value(self.settings.aim_power, s_max)
    }

    /// Warum der Laserpunkt gerade nicht eingeschaltet werden kann.
    pub fn aim_blocker(&self) -> Option<&'static str> {
        if !self.machine.connected {
            Some("Kein Laser verbunden.")
        } else if !self.firmware().is_grbl() {
            Some("Der Laserpunkt ist nur mit GRBL-Steuerungen möglich.")
        } else if self.machine.job_running {
            Some("Während eines Jobs nicht möglich.")
        } else if self.settings.profile.rotary.active_scale().is_some() {
            Some("Mit eingeschalteter Drehachse nicht möglich.")
        } else if self.machine.status.as_ref().is_none_or(|s| s.state != MachineState::Idle)
            || self.machine.head_position().is_none()
        {
            Some("Der Laser muss bereit sein und stehen (nach dem Einschalten zuerst Referenzfahrt).")
        } else {
            None
        }
    }

    /// Knopf „Laserpunkt einschalten“: beim ersten Mal je Sitzung mit Warnhinweis.
    pub fn aim_request(&mut self) {
        if let Some(why) = self.aim_blocker() {
            self.toast(ToastKind::Info, tr(why));
        } else if self.aim.acknowledged {
            self.aim_switch_on();
        } else {
            self.modal = Some(Modal::AimSafety);
        }
    }

    pub fn aim_switch_on(&mut self) {
        if self.aim_blocker().is_some() {
            return;
        }
        let head = self.machine.head_position();
        let now = Instant::now();
        self.aim =
            Aim { pending: true, target: head, since: Some(now), last_keep: Some(now), acknowledged: true, on: false };
        self.device.send(Command::AimOn { s: self.aim_s(), feed: self.settings.profile.jog_speed });
    }

    pub fn aim_switch_off(&mut self) {
        self.device.send(Command::AimOff);
    }

    /// Leistung geändert: sofort übernehmen, wenn der Punkt an ist.
    fn aim_power_changed(&mut self) {
        self.settings.aim_power = self.settings.aim_power.clamp(MIN_POWER, MAX_POWER);
        self.settings.save();
        if self.aim.on {
            self.aim.since = Some(Instant::now());
            self.device.send(Command::AimOn { s: self.aim_s(), feed: self.settings.profile.jog_speed });
        }
    }

    /// Meldung des Treibers.
    pub fn aim_event(&mut self, on: bool, reason: Option<String>) {
        if on {
            self.aim.on = true;
            self.aim.pending = false;
        } else {
            self.aim.dark();
        }
        if let Some(r) = reason {
            self.toast(ToastKind::Info, r);
        }
    }

    /// Fährt mit eingeschaltetem Punkt nach `p` (Maschinenkoordinaten).
    pub fn aim_move_to(&mut self, p: Point) {
        if !self.aim.on {
            return;
        }
        let pr = &self.settings.profile;
        // Mit Referenzfahrt ist die Position verlässlich: nie gegen den Rahmen fahren.
        let homed = self.machine.setting_f64(22).is_some_and(|v| v > 0.0);
        let p = if homed { Point::new(p.x.clamp(0.0, pr.bed_width), p.y.clamp(0.0, pr.bed_height)) } else { p };
        if self.aim.target.is_some_and(|t| (t.x - p.x).abs() < 5e-4 && (t.y - p.y).abs() < 5e-4) {
            return;
        }
        self.aim.target = Some(p);
        self.aim.since = Some(Instant::now());
        self.device.send(Command::AimMove { axes: format!("X{} Y{}", fmt_mm(p.x), fmt_mm(p.y)), feed: pr.jog_speed });
    }

    /// Schritt in Bildschirmrichtung (`factor` × eingestellte Schrittweite).
    pub fn aim_step(&mut self, screen_dir: Point, factor: f64) {
        let Some(t) = self.aim.target else { return };
        let step = self.settings.jog_step * factor;
        // Bei gedrückt gehaltener Taste keine Schlange aufbauen, die nach dem Loslassen weiterläuft.
        let behind = self.machine.head_position().is_some_and(|h| (h - t).length() > 2.5 * step.max(0.4));
        if !behind {
            self.aim_move_to(t + self.settings.profile.screen_to_machine_delta(screen_dir * step));
        }
    }

    /// Pfeiltasten und Esc; `true`, wenn der Laserpunkt die Tasten übernimmt.
    pub fn aim_keys(&mut self, ctx: &egui::Context) -> bool {
        if !self.aim.active() {
            return false;
        }
        // Esc gilt immer, auch bei offenem Fenster oder Eingabefeld
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.aim_switch_off();
            return true;
        }
        if ctx.egui_wants_keyboard_input() || self.modal.is_some() {
            return false;
        }
        let (d, shift) = ctx.input_mut(|i| {
            let shift = i.modifiers.shift;
            let mut d = Point::ZERO;
            for (key, dir) in [
                (egui::Key::ArrowLeft, Point::new(-1.0, 0.0)),
                (egui::Key::ArrowRight, Point::new(1.0, 0.0)),
                (egui::Key::ArrowUp, Point::new(0.0, -1.0)),
                (egui::Key::ArrowDown, Point::new(0.0, 1.0)),
            ] {
                if i.count_and_consume_key(i.modifiers, key) > 0 {
                    d = d + dir;
                }
            }
            (d, shift)
        });
        if d != Point::ZERO {
            self.aim_step(d, if shift { 10.0 } else { 1.0 });
        }
        true
    }

    /// Lebenszeichen an den Treiber; bleibt es aus (Programm hängt, Fenster minimiert), geht der Punkt aus.
    pub fn aim_tick(&mut self, ctx: &egui::Context) {
        if !self.aim.active() {
            return;
        }
        let minimized = ctx.input(|i| i.viewport().minimized == Some(true));
        if !minimized && self.aim.last_keep.is_none_or(|t| t.elapsed() >= KEEP_INTERVAL) {
            self.aim.last_keep = Some(Instant::now());
            self.device.send(Command::AimKeep);
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }

    /// Umriss dessen, was ausgegeben wird (bei „Nur Auswahl“ die Auswahl).
    fn output_bounds(&self) -> Rect {
        vl_cam::output_objects(&self.doc, &self.selection, &self.settings.job)
            .iter()
            .fold(Rect::EMPTY, |r, o| r.union(&o.bounds()))
    }
}

/// Karte „Laserpunkt“ im Reiter „Bewegen“.
pub fn card_ui(app: &mut VectorLumeApp, ui: &mut Ui) {
    let pal = theme::of(ui);
    if app.aim.active() {
        Frame::NONE.fill(pal.danger).corner_radius(egui::CornerRadius::same(8)).inner_margin(Margin::same(6)).show(
            ui,
            |ui| {
                let left = app.aim.remaining().as_secs();
                let text = if app.aim.on {
                    trs(&format!("{} LASER AN – {:.1} %", icon::WARNING, app.settings.aim_power))
                } else {
                    trs(&format!("{} Laser wird eingeschaltet…", icon::WARNING))
                };
                ui.label(RichText::new(text).font(theme::strong_font(15.0)).color(Color32::WHITE));
                let text =
                    trs(&format!("Geht in {}:{:02} von selbst aus; jede Bewegung verlängert.", left / 60, left % 60));
                ui.label(RichText::new(text).small().color(Color32::WHITE));
                let off = Button::new(
                    RichText::new(trs(&format!("{} Laserpunkt ausschalten (Esc)", icon::POWER)))
                        .color(pal.danger)
                        .strong(),
                )
                .fill(Color32::WHITE)
                .min_size(vec2(ui.available_width(), 30.0));
                if ui.add(off).clicked() {
                    app.aim_switch_off();
                }
            },
        );
    } else {
        let why = app.aim_blocker();
        let resp = ui
            .add_enabled(
                why.is_none(),
                Button::new(trs(&format!("{} Laserpunkt einschalten", icon::CROSSHAIR_SIMPLE)))
                    .min_size(vec2(ui.available_width(), 32.0)),
            )
            .on_hover_text(tr(
                "Schaltet den Laser schwach ein, damit du durch die Schutzbrille siehst, wo er auftrifft. Verfahren mit \
                 den Pfeilknöpfen, den Pfeiltasten (Umschalt = 10-fach) oder „Laser per Klick verfahren“.",
            ));
        if let Some(why) = why {
            resp.on_disabled_hover_text(tr(why));
        } else if resp.clicked() {
            app.aim_request();
        }
    }
    ui.horizontal(|ui| {
        ui.label(tr("Leistung"));
        let mut p = app.settings.aim_power;
        let drag = DragValue::new(&mut p).speed(0.02).range(MIN_POWER..=MAX_POWER).fixed_decimals(1).suffix(" %");
        if ui
            .add(drag)
            .on_hover_text(tr("Ist der Punkt nicht zu sehen, in kleinen Schritten erhöhen – höchstens 2 %."))
            .changed()
        {
            app.settings.aim_power = p;
            app.aim_power_changed();
        }
        ui.label(RichText::new(format!("S{}", app.aim_s())).small().color(pal.text_weak));
        if let Some(h) = app.machine.head_position() {
            ui.label(RichText::new(format!("X {:.2}  Y {:.2}", h.x, h.y)).monospace());
        }
    });
}

/// Knöpfe, die den Laser an die Ecken und in die Mitte des Motivs fahren (mit oder ohne Laserpunkt).
pub fn corners_ui(app: &mut VectorLumeApp, ui: &mut Ui) {
    let bounds = app.output_bounds();
    let ready = app.can_jog_to_doc() && !bounds.is_empty();
    ui.horizontal(|ui| {
        ui.label(tr("Motiv anfahren"));
        for (anchor, glyph, tip) in [
            (Anchor::TopLeft, icon::ARROW_UP_LEFT, tr("Ecke hinten links")),
            (Anchor::TopRight, icon::ARROW_UP_RIGHT, tr("Ecke hinten rechts")),
            (Anchor::Center, icon::CROSSHAIR, tr("Mitte des Motivs")),
            (Anchor::BottomLeft, icon::ARROW_DOWN_LEFT, tr("Ecke vorne links")),
            (Anchor::BottomRight, icon::ARROW_DOWN_RIGHT, tr("Ecke vorne rechts")),
        ] {
            let resp = ui.add_enabled(ready, Button::new(glyph)).on_hover_text(tip);
            if resp.clicked() {
                app.move_laser_to_point(anchor.point_in(&bounds));
            }
        }
    });
}

/// Inhalt des Warnhinweises; `Some(true)` = einschalten, `Some(false)` = abbrechen.
pub fn safety_ui(app: &VectorLumeApp, ui: &mut Ui) -> Option<bool> {
    let pal = theme::of(ui);
    ui.label(
        RichText::new(trs(&format!("{} Laser wird dauerhaft eingeschaltet", icon::WARNING)))
            .font(theme::strong_font(18.0))
            .color(pal.danger),
    );
    ui.add_space(6.0);
    ui.label(trs(&format!(
        "Der Laser leuchtet gleich mit {:.1} % Leistung an der jetzigen Stelle. Auch das ist für die Augen gefährlich.",
        app.settings.aim_power
    )));
    ui.add_space(4.0);
    for t in [
        tr("Schutzbrille auf – auch bei allen anderen im Raum. Nie in den Strahl oder seine Spiegelung schauen."),
        tr("Nichts Spiegelndes unter den Laser legen (Metall, Glas, lackierte Flächen)."),
        tr("Nicht lange auf einer Stelle stehen lassen: Papier und Holz können sich verfärben."),
        tr("Dabeibleiben. Reißt die USB-Verbindung ab, kann der Punkt weiterleuchten – dann am Laser ausschalten."),
    ] {
        ui.label(format!("• {t}"));
    }
    ui.add_space(4.0);
    ui.label(tr("Ausschalten: Esc oder der rote Knopf. Nach zwei Minuten ohne Bewegung geht er von selbst aus."));
    ui.add_space(8.0);
    let mut answer = None;
    ui.horizontal(|ui| {
        let on = Button::new(RichText::new(tr("Brille ist auf, einschalten")).color(Color32::WHITE)).fill(pal.danger);
        if ui.add(on).clicked() {
            answer = Some(true);
        }
        if ui.button(tr("Abbrechen")).clicked() {
            answer = Some(false);
        }
    });
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_is_exact_and_capped() {
        assert_eq!(s_value(0.5, 1000.0), 5);
        assert_eq!(s_value(0.5, 255.0), 1);
        assert_eq!(s_value(0.5, 10_000.0), 50);
        assert_eq!(s_value(80.0, 1000.0), 20, "höchstens 2 %");
        for bad in [f64::NAN, f64::INFINITY, -5.0, 0.0] {
            assert_eq!(s_value(bad, 1000.0), 1);
        }
    }
}
