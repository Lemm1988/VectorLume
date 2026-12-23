//! Arbeitsfläche: Darstellung von Bett, Objekten und Vorschau sowie Maus-Interaktion.

use crate::app::{Tool, VectorLumeApp};
use crate::i18n::{tr, trs};
use crate::snapping::{Guide, SnapHint, SnapTargets};
use crate::theme;
use egui::epaint::Vertex;
use egui::{
    Color32, CursorIcon, Mesh, PointerButton, Pos2, Sense, Shape, Stroke, TextureHandle, TextureId, Vec2, pos2, vec2,
};
use std::collections::HashMap;
use std::sync::Arc;
use vl_cam::{BlockKind, Job, Op};
use vl_core::nodes::{HandleRef, NodeRef};
use vl_core::primitive::Primitive;
use vl_core::trim::Trim;
use vl_core::{Affine, ImageObject, Object, ObjectId, Point, Polyline, Rect as DRect, Shape as DocShape, VectorPath};

const RULER: f32 = 22.0;
pub(crate) const HANDLE: f32 = 5.0;
/// Fangradius in Bildschirmpunkten.
const SNAP_PX: f64 = 8.0;
const MIN_ZOOM: f32 = 0.05;
const MAX_ZOOM: f32 = 400.0;

// ------------------------------------------------------------------ Ansicht

pub struct View {
    pub zoom: f32,
    pub pan: Vec2,
    fit_request: Option<Option<DRect>>,
    initialized: bool,
    /// Mausposition im Dokument (für die Statusleiste).
    pub cursor: Option<Point>,
    /// Sichtbarer Ausschnitt im Dokument (z. B. zum Einfügen in der Mitte der Ansicht).
    pub visible: Option<DRect>,
    /// Abbildung Dokument → Bildschirm im letzten Bild (z. B. für Oberflächentests).
    pub(crate) tf: Option<ViewTf>,
    /// Zoom aus Menü/Tastatur, wird im nächsten Frame um die Bildmitte angewendet.
    pending_zoom: f32,
    /// Solange der Benutzer die Ansicht nicht verändert hat, wird bei Größenänderung neu eingepasst.
    user_moved: bool,
    last_size: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 2.0,
            pan: Vec2::ZERO,
            fit_request: Some(None),
            initialized: false,
            cursor: None,
            visible: None,
            tf: None,
            pending_zoom: 1.0,
            user_moved: false,
            last_size: Vec2::ZERO,
        }
    }
}

impl View {
    /// `None` = ganze Arbeitsfläche.
    pub fn request_fit(&mut self, r: Option<DRect>) {
        self.fit_request = Some(r);
        self.user_moved = false;
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.pending_zoom *= factor;
        self.user_moved = true;
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ViewTf {
    origin: Pos2,
    zoom: f32,
}

impl ViewTf {
    pub(crate) fn to_screen(self, p: Point) -> Pos2 {
        pos2(self.origin.x + p.x as f32 * self.zoom, self.origin.y + p.y as f32 * self.zoom)
    }

    pub(crate) fn to_doc(self, p: Pos2) -> Point {
        Point::new(((p.x - self.origin.x) / self.zoom) as f64, ((p.y - self.origin.y) / self.zoom) as f64)
    }

    pub(crate) fn affine(&self) -> Affine {
        let z = self.zoom as f64;
        Affine([z, 0.0, 0.0, z, self.origin.x as f64, self.origin.y as f64])
    }

    fn rect(&self, r: &DRect) -> egui::Rect {
        egui::Rect::from_two_pos(self.to_screen(r.min), self.to_screen(r.max))
    }
}

fn p2(p: Point) -> Pos2 {
    pos2(p.x as f32, p.y as f32)
}

// ------------------------------------------------------------------ Caches

/// Linienstück, das das Trimm-Werkzeug entfernen würde: Objekt, Nummer des abgeflachten Linienzugs, Ergebnis.
pub struct TrimHit {
    id: ObjectId,
    polyline: usize,
    trim: Trim,
}

fn transformed(poly: &Polyline, t: &Affine) -> Polyline {
    Polyline::new(poly.points.iter().map(|p| t.apply(*p)).collect(), poly.closed)
}

struct CachedGeom {
    scale: f64,
    key: (usize, usize),
    polys: Arc<Vec<Polyline>>,
    bounds: DRect,
}

/// Linienzug als Strich. Geschlossene Züge werden als offener Zug zurück zum Start gezeichnet: epaint kappt spitze
/// Ecken nur bei offenen Zügen, bei geschlossenen zieht es jede Ecke auf Gehrung. Eine fast vollständige Kehrtwende –
/// etwa die Spitze eines dünnen nachgezeichneten Strichs – würde dort zu einer langen Nadel quer über die
/// Arbeitsfläche. Doppelte Punkte entfallen (drei gleiche hintereinander ergäben ungültige Eckpunkte).
pub fn outline(mut pts: Vec<Pos2>, closed: bool, stroke: Stroke) -> Shape {
    pts.dedup();
    if closed && pts.len() >= 3 && pts.first() != pts.last() {
        pts.push(pts[0]);
    }
    if pts.len() < 2 {
        return Shape::Noop;
    }
    Shape::line(pts, stroke)
}

/// Abgeflachte Pfade im lokalen Objektsystem (werden nur bei Formänderung neu berechnet).
#[derive(Default)]
pub struct GeomCache {
    map: HashMap<ObjectId, CachedGeom>,
}

impl GeomCache {
    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub(crate) fn local(&mut self, obj: &Object) -> Option<(Arc<Vec<Polyline>>, DRect)> {
        let DocShape::Path(path) = &obj.shape else { return None };
        let scale = obj.transform.mean_scale();
        let key = (path.subpaths.len(), path.segment_count());
        let valid =
            self.map.get(&obj.id).is_some_and(|c| c.key == key && scale / c.scale < 2.0 && c.scale / scale < 2.0);
        if !valid {
            let polys = path.flatten(&Affine::IDENTITY, 0.02 / scale);
            let bounds = vl_core::path::bounds_of(&polys);
            self.map.insert(obj.id, CachedGeom { scale, key, polys: Arc::new(polys), bounds });
        }
        self.map.get(&obj.id).map(|c| (c.polys.clone(), c.bounds))
    }

    /// Nach einer Formänderung, die die Segmentanzahl nicht ändert (z. B. Knoten verschieben).
    pub fn invalidate(&mut self, id: ObjectId) {
        self.map.remove(&id);
    }

    fn retain(&mut self, ids: impl Fn(&ObjectId) -> bool) {
        self.map.retain(|k, _| ids(k));
    }
}

#[derive(Default)]
pub struct TextureCache {
    images: HashMap<(usize, [u64; 6], u64), (TextureHandle, u64)>,
    preview: Vec<TextureHandle>,
    preview_generation: u64,
    frame: u64,
}

/// Kennung eines Zuschnitts für den Textur-Zwischenspeicher.
fn clip_key(clip: &[Vec<Point>]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for ring in clip {
        ring.len().hash(&mut h);
        for p in ring {
            (p.x.to_bits(), p.y.to_bits()).hash(&mut h);
        }
    }
    h.finish()
}

/// Höchstens so viele Pixel pro Seite in einer Textur (Grafikkarten-Grenzen).
const MAX_TEXTURE_SIDE: usize = 4096;

/// Mit Entrauschen oder Schärfen kleiner, damit Regler flüssig bleiben (die Vorschau ist selten breiter).
const MAX_FILTER_TEXTURE_SIDE: usize = 2048;

fn downsample_step(w: usize, h: usize) -> usize {
    w.max(h).div_ceil(MAX_TEXTURE_SIDE).max(1)
}

impl TextureCache {
    /// `scale`: mittlere Skalierung des Objekts (die Filterradien sind in mm auf dem Werkstück angegeben).
    fn image(&mut self, ctx: &egui::Context, img: &ImageObject, scale: f64) -> TextureId {
        let src = &img.image;
        let (w, h) = (src.width as usize, src.height as usize);
        let a = &img.adjust;
        let step = if a.filters() { w.max(h).div_ceil(MAX_FILTER_TEXTURE_SIDE).max(1) } else { downsample_step(w, h) };
        let (tw, th) = (w.div_ceil(step), h.div_ceil(step));
        // Texturpixel in mm; nur mit Filtern Teil der Kennung, sonst erzwingt Skalieren keine neue Textur
        let cell_mm = img.width_mm * scale / tw.max(1) as f64;
        let sharpen = if a.sharpens() {
            [a.sharpen.to_bits(), (a.sharpen_radius / cell_mm * 20.0).round() as u64]
        } else {
            [0; 2]
        };
        let denoise = if a.denoises() { (a.denoise / cell_mm).round().max(1.0) as u64 } else { 0 };
        let key = (
            Arc::as_ptr(&img.image) as usize,
            [a.brightness.to_bits(), a.contrast.to_bits(), a.gamma.to_bits(), sharpen[0], sharpen[1], denoise],
            clip_key(&img.clip),
        );
        let frame = self.frame;
        if let Some((tex, used)) = self.images.get_mut(&key) {
            *used = frame;
            return tex.id();
        }
        let mut raw: Vec<u8> = (0..th)
            .flat_map(|y| (0..tw).map(move |x| (x, y)))
            .map(|(x, y)| src.pixels[(y * step).min(h - 1) * w + (x * step).min(w - 1)])
            .collect();
        a.filter_pixels(&mut raw, tw, th, cell_mm);
        let lut: Vec<u8> = (0..=255u8).map(|v| (a.apply(v as f32 / 255.0) * 255.0).round() as u8).collect();
        let pixels = raw.into_iter().map(|v| lut[v as usize]);
        // Zugeschnittene Bilder: außerhalb durchsichtig
        let color = match img.clip_mask(tw, th) {
            Some(mask) => {
                let rgba: Vec<u8> =
                    pixels.zip(mask).flat_map(|(v, inside)| [v, v, v, if inside { 255 } else { 0 }]).collect();
                egui::ColorImage::from_rgba_unmultiplied([tw, th], &rgba)
            }
            None => egui::ColorImage::from_gray_iter([tw, th], pixels),
        };
        let tex = ctx.load_texture("bild", color, egui::TextureOptions::LINEAR);
        let id = tex.id();
        self.images.insert(key, (tex, frame));
        id
    }

    fn preview(&mut self, ctx: &egui::Context, job: &Job, generation: u64) -> &[TextureHandle] {
        if self.preview_generation != generation {
            self.preview_generation = generation;
            self.preview = job
                .toolpath
                .rasters
                .iter()
                .map(|r| {
                    let r = &r.result;
                    let step = downsample_step(r.cols, r.rows);
                    let (tw, th) = (r.cols.div_ceil(step), r.rows.div_ceil(step));
                    let mut rgba = Vec::with_capacity(tw * th * 4);
                    for y in 0..th {
                        for x in 0..tw {
                            let v = r.get((x * step).min(r.cols - 1), (y * step).min(r.rows - 1));
                            rgba.extend_from_slice(&[255, 255, 255, (v.clamp(0.0, 1.0) * 255.0) as u8]);
                        }
                    }
                    let img = egui::ColorImage::from_rgba_unmultiplied([tw, th], &rgba);
                    ctx.load_texture("vorschau", img, egui::TextureOptions::NEAREST)
                })
                .collect();
        }
        &self.preview
    }

    fn end_frame(&mut self) {
        self.frame += 1;
        let frame = self.frame;
        self.images.retain(|_, (_, used)| frame - *used < 600);
    }
}

fn textured_quad(painter: &egui::Painter, tex: TextureId, corners: [Pos2; 4], tint: Color32) {
    let mut mesh = Mesh::with_texture(tex);
    let uvs = [pos2(0.0, 0.0), pos2(1.0, 0.0), pos2(1.0, 1.0), pos2(0.0, 1.0)];
    for i in 0..4 {
        mesh.vertices.push(Vertex { pos: corners[i], uv: uvs[i], color: tint });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

// ------------------------------------------------------------------ Interaktion

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Handle {
    /// 0 = oben links, 1 = oben rechts, 2 = unten rechts, 3 = unten links
    Corner(u8),
    /// 0 = oben, 1 = rechts, 2 = unten, 3 = links
    Edge(u8),
    Rotate,
}

pub enum Drag {
    None,
    Pan,
    Move { start: Point, originals: Vec<(ObjectId, Affine)>, bounds: DRect, targets: SnapTargets },
    Scale { handle: Handle, bounds: DRect, originals: Vec<(ObjectId, Affine)> },
    Rotate { center: Point, start_angle: f64, originals: Vec<(ObjectId, Affine)> },
    Band { start: Point, additive: bool },
    Create { tool: Tool, start: Point },
    NodeMove { node: NodeRef, targets: SnapTargets },
    NodeHandle { handle: HandleRef, targets: SnapTargets },
}

impl Drag {
    pub fn is_idle(&self) -> bool {
        matches!(self, Drag::None)
    }
}

fn handle_positions(r: egui::Rect) -> Vec<(Handle, Pos2)> {
    let c = r.center();
    vec![
        (Handle::Corner(0), r.left_top()),
        (Handle::Corner(1), r.right_top()),
        (Handle::Corner(2), r.right_bottom()),
        (Handle::Corner(3), r.left_bottom()),
        (Handle::Edge(0), pos2(c.x, r.top())),
        (Handle::Edge(1), pos2(r.right(), c.y)),
        (Handle::Edge(2), pos2(c.x, r.bottom())),
        (Handle::Edge(3), pos2(r.left(), c.y)),
        (Handle::Rotate, pos2(c.x, r.top() - 24.0)),
    ]
}

fn snap_angle(a: f64, step_deg: f64) -> f64 {
    let s = step_deg.to_radians();
    (a / s).round() * s
}

impl VectorLumeApp {
    /// Alt hält das Fangen vorübergehend an.
    fn snapping_suspended(&self) -> bool {
        self.ctx.input(|i| i.modifiers.alt)
    }

    pub(crate) fn snap(&self, p: Point) -> Point {
        if !self.settings.snap_to_grid || self.snapping_suspended() {
            return p;
        }
        // in Maschinenkoordinaten runden, damit gespiegelte Achsen auf runden Werten landen
        let g = crate::units::snap_grid(self.settings.grid_snap_mm);
        let profile = &self.settings.profile;
        let m = profile.doc_to_machine(p);
        profile.machine_to_doc(Point::new((m.x / g).round() * g, (m.y / g).round() * g))
    }

    /// Fängt `p` an den Objekten in `targets` (Knoten, Mitten, Ausrichtung), sonst am Raster.
    pub(crate) fn snap_to(&mut self, p: Point, targets: &SnapTargets, tol: f64) -> Point {
        if self.settings.snap_to_objects
            && !self.snapping_suspended()
            && let Some((q, hint)) = targets.snap_point(p, tol)
        {
            self.snap_hint = Some(hint);
            return q;
        }
        self.snap(p)
    }

    /// Wie `snap_to`, mit allen sichtbaren Objekten als Ziel (zwischengespeichert bis zur nächsten Änderung).
    fn snap_cursor(&mut self, p: Point, tol: f64) -> Point {
        if !self.settings.snap_to_objects {
            return self.snap(p);
        }
        if self.snap_all.as_ref().is_none_or(|(rev, _)| *rev != self.revision) {
            self.snap_all = Some((self.revision, Arc::new(SnapTargets::collect(&self.doc, |_| false))));
        }
        let targets = self.snap_all.as_ref().map(|(_, t)| t.clone()).unwrap_or_default();
        self.snap_to(p, &targets, tol)
    }

    /// Fangziele beim Ziehen: alles Sichtbare außer den Objekten in `skip`.
    pub(crate) fn snap_targets_except(&self, skip: &[ObjectId]) -> SnapTargets {
        if self.settings.snap_to_objects {
            SnapTargets::collect(&self.doc, |id| skip.contains(&id))
        } else {
            SnapTargets::default()
        }
    }

    fn originals(&self) -> Vec<(ObjectId, Affine)> {
        self.doc.objects_in(&self.selection).map(|o| (o.id, o.transform)).collect()
    }

    /// Läuft bei jedem Bild während des Ziehens – daher über eine Tabelle statt `get_mut` je Objekt.
    fn apply_originals(&mut self, originals: &[(ObjectId, Affine)], t: &Affine) {
        let by_id: HashMap<ObjectId, &Affine> = originals.iter().map(|(id, a)| (*id, a)).collect();
        for o in self.doc.objects.iter_mut() {
            if let Some(orig) = by_id.get(&o.id) {
                o.transform = orig.then(t);
            }
        }
    }

    /// Objekt unter dem Punkt (Toleranz in mm). Vorrang hat eine getroffene Linie (die nächste, bei Gleichstand die
    /// oberste). Sonst gewinnt das kleinste Objekt, in dessen Fläche der Punkt liegt – Bilder und Texte zählen mit
    /// ihrem Rahmen. So bleibt anklickbar, was in einer größeren Form liegt, etwa Schrift in einer Vorlage, auch wenn
    /// die Vorlage darüber liegt.
    pub(crate) fn hit_test(&mut self, p: Point, tol: f64) -> Option<ObjectId> {
        let mut edge: Option<(f64, ObjectId)> = None;
        let mut inside: Option<(f64, ObjectId)> = None;
        let consider = |best: &mut Option<(f64, ObjectId)>, key: f64, id: ObjectId| {
            // von oben nach unten: bei Gleichstand bleibt das obere
            if best.is_none_or(|(k, _)| key < k) {
                *best = Some((key, id));
            }
        };
        for idx in (0..self.doc.objects.len()).rev() {
            let obj = &self.doc.objects[idx];
            if !self.doc.layers[obj.layer].selectable() {
                continue;
            }
            match &obj.shape {
                DocShape::Image(img) => {
                    if let Some(inv) = obj.transform.inverse()
                        && img.local_rect().expanded(tol).contains(inv.apply(p))
                    {
                        let r = obj.transform.transform_rect(&img.local_rect());
                        consider(&mut inside, r.width() * r.height(), obj.id);
                    }
                }
                DocShape::Path(_) => {
                    let Some((polys, bounds)) = self.geom.local(obj) else { continue };
                    let world = obj.transform.transform_rect(&bounds);
                    if !world.expanded(tol).contains(p) {
                        continue;
                    }
                    let Some(inv) = obj.transform.inverse() else { continue };
                    let local = inv.apply(p);
                    let scale = obj.transform.mean_scale();
                    let d = polys.iter().map(|pl| pl.distance_to(local)).fold(f64::INFINITY, f64::min) * scale;
                    if d <= tol {
                        consider(&mut edge, d, obj.id);
                    } else if obj.text.is_some() || vl_core::path::point_in_polylines(local, &polys) {
                        consider(&mut inside, world.width() * world.height(), obj.id);
                    }
                }
            }
        }
        edge.or(inside).map(|(_, id)| id)
    }

    /// Linienstück unter dem Mauszeiger für das Trimm-Werkzeug. Ziele sind Pfade auf auswählbaren Ebenen (keine
    /// Texte); geschnitten wird an allem Sichtbaren, auch an anderen Teilen desselben Objekts und an sich selbst.
    pub(crate) fn trim_hit(&mut self, p: Point, tol: f64) -> Option<TrimHit> {
        let mut best: Option<(f64, ObjectId, usize)> = None;
        for obj in &self.doc.objects {
            if !self.doc.layers[obj.layer].selectable() || obj.text.is_some() {
                continue;
            }
            let Some((polys, bounds)) = self.geom.local(obj) else { continue };
            if !obj.transform.transform_rect(&bounds).expanded(tol).contains(p) {
                continue;
            }
            let Some(inv) = obj.transform.inverse() else { continue };
            let (local, scale) = (inv.apply(p), obj.transform.mean_scale());
            for (k, poly) in polys.iter().enumerate() {
                let d = poly.distance_to(local) * scale;
                if d <= tol && best.is_none_or(|b| d < b.0) {
                    best = Some((d, obj.id, k));
                }
            }
        }
        let (_, id, k) = best?;
        let obj = self.doc.get(id)?;
        let target = transformed(self.geom.local(obj)?.0.get(k)?, &obj.transform);
        let tb = target.bounds().expanded(1e-6);
        let mut cutters = Vec::new();
        for obj in &self.doc.objects {
            if !self.doc.layers[obj.layer].visible {
                continue;
            }
            let Some((polys, bounds)) = self.geom.local(obj) else { continue };
            if !obj.transform.transform_rect(&bounds).intersects(&tb) {
                continue;
            }
            for (j, poly) in polys.iter().enumerate() {
                if obj.id != id || j != k {
                    cutters.push(transformed(poly, &obj.transform));
                }
            }
        }
        let refs: Vec<&Polyline> = cutters.iter().collect();
        Some(TrimHit { id, polyline: k, trim: vl_core::trim::trim_at(&target, &refs, p) })
    }

    /// Ersetzt den getroffenen Teilpfad durch die verbleibenden Stücke; ein leeres Objekt wird gelöscht.
    pub(crate) fn apply_trim(&mut self, hit: TrimHit) {
        let Some(obj) = self.doc.get(hit.id) else { return };
        let DocShape::Path(path) = &obj.shape else { return };
        let Some(inv) = obj.transform.inverse() else { return };
        let Some(path) = vl_core::trim::replace_polyline(path, hit.polyline, &hit.trim.kept, &inv) else { return };
        self.checkpoint();
        if path.subpaths.is_empty() {
            self.doc.remove(&[hit.id]);
            self.selection.retain(|s| *s != hit.id);
        } else if let Some(o) = self.doc.get_mut(hit.id) {
            o.shape = DocShape::Path(path);
            self.geom.invalidate(hit.id);
        }
        self.trim_hover = None;
        self.mark_changed();
    }

    fn create_shape(&mut self, tool: Tool, a: Point, b: Point, shift: bool) {
        let r = DRect::from_points(a, b);
        let o = &self.tool_options;
        let mut primitive = None;
        let (name, path) = match tool {
            Tool::Rect => {
                let (w, h) = if shift {
                    (r.width().max(r.height()), r.width().max(r.height()))
                } else {
                    (r.width(), r.height())
                };
                let x = if b.x < a.x { a.x - w } else { a.x };
                let y = if b.y < a.y { a.y - h } else { a.y };
                let rect = Primitive::Rect { x, y, width: w, height: h, radius: o.corner_radius };
                primitive = Some(rect);
                (tr("Rechteck"), rect.path())
            }
            Tool::Ellipse => {
                let (w, h) = if shift {
                    (r.width().max(r.height()), r.width().max(r.height()))
                } else {
                    (r.width(), r.height())
                };
                let x = if b.x < a.x { a.x - w } else { a.x };
                let y = if b.y < a.y { a.y - h } else { a.y };
                (tr("Ellipse"), VectorPath::ellipse(Point::new(x + w / 2.0, y + h / 2.0), w / 2.0, h / 2.0))
            }
            Tool::Line => {
                let mut end = b;
                if shift {
                    let d = b - a;
                    let ang = snap_angle(d.y.atan2(d.x), 45.0);
                    end = a + Point::new(ang.cos(), ang.sin()) * d.length();
                }
                (tr("Linie"), VectorPath::line(a, end))
            }
            Tool::Polygon => {
                let p = Primitive::Polygon { center: a, radius: a.distance(b), sides: o.polygon_sides };
                primitive = Some(p);
                (tr("Vieleck"), p.path())
            }
            Tool::Star => {
                let p =
                    Primitive::Star { center: a, radius: a.distance(b), inner: o.star_inner, points: o.star_points };
                primitive = Some(p);
                (tr("Stern"), p.path())
            }
            Tool::Select | Tool::Text | Tool::Barcode | Tool::Node | Tool::Measure | Tool::Trim | Tool::Tabs => return,
        };
        let size = path.bounds(&Affine::IDENTITY);
        if size.width() < 0.2 && size.height() < 0.2 {
            return;
        }
        self.checkpoint();
        let id = self.doc.add_path(name, self.current_layer, path);
        if let Some(obj) = self.doc.get_mut(id) {
            obj.primitive = primitive;
        }
        self.selection = vec![id];
        self.mark_changed();
        self.tool = Tool::Select;
    }

    pub fn canvas_ui(&mut self, ui: &mut egui::Ui) {
        let pal = theme::of(ui);
        let dark = ui.visuals().dark_mode;
        let ctx = ui.ctx().clone();
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, pal.canvas);
        let work = egui::Rect::from_min_max(rect.min + vec2(RULER, RULER), rect.max);
        let profile = self.settings.profile.clone();
        let bed = profile.bed_rect();

        // Einpassen (auch nach Größenänderung des Fensters, solange die Ansicht unverändert ist)
        if self.view.last_size != work.size() {
            if !self.view.user_moved && self.view.fit_request.is_none() {
                self.view.fit_request = Some(None);
            }
            self.view.last_size = work.size();
        }
        if let Some(target) = self.view.fit_request.take().or(if self.view.initialized { None } else { Some(None) }) {
            let r = target.filter(|r| !r.is_empty()).unwrap_or(bed);
            let margin = 0.06 * r.width().max(r.height()).max(10.0);
            let r = r.expanded(margin);
            let zoom =
                (work.width() / r.width() as f32).min(work.height() / r.height() as f32).clamp(MIN_ZOOM, MAX_ZOOM);
            self.view.zoom = zoom;
            let size = vec2(r.width() as f32 * zoom, r.height() as f32 * zoom);
            self.view.pan = (work.size() - size) / 2.0 - vec2(r.min.x as f32 * zoom, r.min.y as f32 * zoom);
            self.view.initialized = true;
        }

        // Zoom (Mausrad) und Verschieben (mittlere Maustaste oder Leertaste + ziehen)
        let space = ui.input(|i| i.key_down(egui::Key::Space)) && !ctx.egui_wants_keyboard_input();
        if let Some(hover) = resp.hover_pos() {
            let (scroll, zoom_delta) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let factor = (scroll * 0.0018).exp() * zoom_delta;
            if (factor - 1.0).abs() > 1e-4 {
                let tf = ViewTf { origin: work.min + self.view.pan, zoom: self.view.zoom };
                let doc = tf.to_doc(hover);
                let new_zoom = (self.view.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
                let origin = hover - vec2(doc.x as f32 * new_zoom, doc.y as f32 * new_zoom);
                self.view.zoom = new_zoom;
                self.view.pan = origin - work.min;
                self.view.user_moved = true;
            }
        }
        if self.view.pending_zoom != 1.0 {
            let center = work.center();
            let tf = ViewTf { origin: work.min + self.view.pan, zoom: self.view.zoom };
            let doc = tf.to_doc(center);
            let new_zoom = (self.view.zoom * self.view.pending_zoom).clamp(MIN_ZOOM, MAX_ZOOM);
            self.view.zoom = new_zoom;
            self.view.pan = center - vec2(doc.x as f32 * new_zoom, doc.y as f32 * new_zoom) - work.min;
            self.view.pending_zoom = 1.0;
        }
        if resp.dragged_by(PointerButton::Middle) || (space && resp.dragged_by(PointerButton::Primary)) {
            self.view.pan += resp.drag_delta();
            self.view.user_moved = true;
            ctx.set_cursor_icon(CursorIcon::Grabbing);
        } else if space && resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::Grab);
        }

        let tf = ViewTf { origin: work.min + self.view.pan, zoom: self.view.zoom };
        let vt = tf.affine();
        self.view.visible = Some(DRect::from_points(tf.to_doc(work.min), tf.to_doc(work.max)));
        self.view.tf = Some(tf);
        let clip = painter.with_clip_rect(work);
        self.view.cursor = resp.hover_pos().filter(|p| work.contains(*p)).map(|p| tf.to_doc(p));

        // Bett und Raster
        let bed_screen = tf.rect(&bed);
        clip.rect_filled(bed_screen, 2.0, pal.bed);
        crate::camera::paint_overlay(self, &clip, bed_screen);
        let minor = crate::units::nice_step(8.0 / tf.zoom as f64);
        let major = crate::units::nice_step(minor * (crate::units::subdivisions() as f64 - 0.1));
        let visible = DRect::from_points(tf.to_doc(work.min), tf.to_doc(work.max));
        let (flip_x, flip_y) = axis_flips(&profile);
        let draw_lines = |step: f64, color: Color32| {
            if step * tf.zoom as f64 >= 6.0 {
                for (_, x) in machine_ticks(visible.min.x.max(0.0), visible.max.x.min(bed.max.x), step, &flip_x) {
                    clip.line_segment(
                        [tf.to_screen(Point::new(x, 0.0)), tf.to_screen(Point::new(x, bed.max.y))],
                        Stroke::new(1.0, color),
                    );
                }
                for (_, y) in machine_ticks(visible.min.y.max(0.0), visible.max.y.min(bed.max.y), step, &flip_y) {
                    clip.line_segment(
                        [tf.to_screen(Point::new(0.0, y)), tf.to_screen(Point::new(bed.max.x, y))],
                        Stroke::new(1.0, color),
                    );
                }
            }
        };
        draw_lines(minor, pal.grid_minor);
        draw_lines(major, pal.grid_major);
        clip.rect_stroke(bed_screen, 2.0, Stroke::new(1.0, pal.grid_major), egui::StrokeKind::Outside);
        // Nullpunkt der Maschine markieren
        let origin_doc = profile.machine_to_doc(Point::ZERO);
        let o = tf.to_screen(origin_doc);
        clip.circle_filled(o, 4.0, pal.accent);

        // Objekte
        let preview_active = self.preview.active;
        let ppm = 1.0 / tf.zoom as f64;
        self.snap_hint = None;
        let objects_alpha = if preview_active { 0.22 } else { 1.0 };
        let selected_ids: std::collections::HashSet<ObjectId> = self.selection.iter().copied().collect();
        for idx in 0..self.doc.objects.len() {
            let obj = &self.doc.objects[idx];
            let layer = &self.doc.layers[obj.layer];
            if !layer.visible {
                continue;
            }
            let mut color = theme::layer_color(layer.color);
            if !dark && layer.color.iter().all(|&c| c > 215) {
                color = Color32::from_gray(140);
            }
            let alpha = objects_alpha * if layer.settings.output { 1.0 } else { 0.35 };
            let color = color.gamma_multiply(alpha);
            let selected = selected_ids.contains(&obj.id);
            match &obj.shape {
                DocShape::Image(img) => {
                    let corners = img.local_rect().corners().map(|c| p2(obj.transform.then(&vt).apply(c)));
                    let screen_bb = egui::Rect::from_points(&corners);
                    if !screen_bb.intersects(work) {
                        continue;
                    }
                    let tex = self.textures.image(&ctx, img, obj.transform.mean_scale());
                    textured_quad(&clip, tex, corners, Color32::WHITE.gamma_multiply(objects_alpha));
                    let mut pts = corners.to_vec();
                    pts.push(corners[0]);
                    clip.add(Shape::line(pts, Stroke::new(if selected { 1.5 } else { 1.0 }, color)));
                }
                DocShape::Path(_) => {
                    let Some((polys, bounds)) = self.geom.local(obj) else { continue };
                    let full = obj.transform.then(&vt);
                    let screen_bb = full.transform_rect(&bounds);
                    if !egui::Rect::from_min_max(p2(screen_bb.min), p2(screen_bb.max)).expand(2.0).intersects(work) {
                        continue;
                    }
                    let stroke = Stroke::new(
                        if selected { 1.8 } else { 1.2 },
                        if selected && !preview_active { pal.selection } else { color },
                    );
                    for poly in polys.iter() {
                        let pts: Vec<Pos2> = poly.points.iter().map(|p| p2(full.apply(*p))).collect();
                        if pts.len() < 2 {
                            continue;
                        }
                        clip.add(outline(pts, poly.closed, stroke));
                    }
                }
            }
        }

        if preview_active && let Some(job) = self.preview.job.clone() {
            let generation = self.preview.texture_generation;
            let textures: Vec<TextureId> =
                self.textures.preview(&ctx, &job, generation).iter().map(|t| t.id()).collect();
            self.draw_job(&clip, &tf, pal, dark, &job, self.preview.progress, &textures, true);
        }
        if self.trace.open
            && let Some(paths) = self.trace.result.clone()
        {
            let stroke = Stroke::new(1.4, pal.accent);
            for path in paths.iter() {
                for poly in path.flatten(&vt, 0.4) {
                    let pts: Vec<Pos2> = poly.points.iter().map(|p| p2(*p)).collect();
                    clip.add(outline(pts, poly.closed, stroke));
                }
            }
        }
        if self.test.open
            && self.test.show_on_canvas
            && let Some(job) = self.test.job.clone()
        {
            self.draw_job(&clip, &tf, pal, dark, &job, 1.0, &[], false);
        }

        if self.move_by_click {
            clip.text(
                work.left_top() + vec2(12.0, 10.0),
                egui::Align2::LEFT_TOP,
                tr("Klick fährt den Laser dorthin – Esc beendet"),
                egui::FontId::proportional(13.0),
                pal.accent,
            );
        }

        if self.aim.active() {
            let text = trs(&format!("LASER AN ({:.1} %) – Esc schaltet aus", self.settings.aim_power));
            let galley = clip.layout_no_wrap(text, egui::FontId::proportional(16.0), egui::Color32::WHITE);
            let r = egui::Rect::from_center_size(
                egui::pos2(work.center().x, work.top() + 22.0),
                galley.size() + vec2(24.0, 12.0),
            );
            clip.rect_filled(r, 6.0, pal.danger);
            clip.galley(r.min + vec2(12.0, 6.0), galley, egui::Color32::WHITE);
        }

        // Laserkopf und Benutzer-Ursprung
        if let Some(head) = self.machine.head_position() {
            let p = tf.to_screen(profile.machine_to_doc(head));
            let c = pal.danger;
            if self.aim.active() {
                clip.circle_filled(p, 12.0, c.gamma_multiply(0.35));
                clip.circle_filled(p, 4.0, c);
            }
            clip.circle_stroke(p, 7.0, Stroke::new(1.5, c));
            clip.line_segment([p - vec2(11.0, 0.0), p + vec2(11.0, 0.0)], Stroke::new(1.0, c));
            clip.line_segment([p - vec2(0.0, 11.0), p + vec2(0.0, 11.0)], Stroke::new(1.0, c));
        }
        // „Job fortsetzen“: wo als Erstes wieder gelasert wird
        if let Some(st) = &self.resume.state
            && self.resume.open
            && let Some(m) = st.marker()
        {
            let p = tf.to_screen(m);
            let b = tf.rect(&st.job.design_bounds);
            let stroke = Stroke::new(1.5, pal.success);
            clip.extend(Shape::dashed_line(
                &[egui::pos2(b.left() - 12.0, p.y), egui::pos2(b.right() + 12.0, p.y)],
                stroke,
                6.0,
                4.0,
            ));
            clip.circle_stroke(p, 6.0, stroke);
            clip.line_segment([p - vec2(10.0, 0.0), p + vec2(10.0, 0.0)], stroke);
            clip.line_segment([p - vec2(0.0, 10.0), p + vec2(0.0, 10.0)], stroke);
            clip.text(
                egui::pos2(b.right() + 16.0, p.y),
                egui::Align2::LEFT_CENTER,
                tr("Fortsetzen ab hier"),
                egui::FontId::proportional(12.0),
                pal.success,
            );
        }
        // Startet der Job nicht an seiner Stelle, zeigt ein gestrichelter Rahmen, wo er tatsächlich landet
        if !preview_active && let Some(out) = self.output_footprint() {
            let r = tf.rect(&out);
            let stroke = Stroke::new(1.5, pal.success);
            clip.extend(Shape::dashed_line(
                &[r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()],
                stroke,
                7.0,
                4.0,
            ));
            clip.text(
                r.left_top() + vec2(0.0, -3.0),
                egui::Align2::LEFT_BOTTOM,
                tr("Wird hier gelasert"),
                egui::FontId::proportional(11.0),
                pal.success,
            );
        }
        if self.settings.job.start_from == vl_cam::StartFrom::UserOrigin {
            let p = tf.to_screen(profile.machine_to_doc(self.settings.job.user_origin));
            clip.circle_stroke(p, 5.0, Stroke::new(1.5, pal.success));
            clip.text(
                p + vec2(7.0, -7.0),
                egui::Align2::LEFT_BOTTOM,
                "U",
                egui::FontId::proportional(11.0),
                pal.success,
            );
        }

        if self.print_cut.open {
            crate::print_cut::draw(&self.print_cut, &clip, &tf, pal);
        }

        // Auswahlrahmen und Griffe
        let sel_bounds = self.selection_bounds();
        let sel_screen = (!sel_bounds.is_empty() && !preview_active && self.tool != Tool::Node && self.warp.is_none())
            .then(|| tf.rect(&sel_bounds));
        if self.tool == Tool::Node && !preview_active {
            self.node_sync();
            self.draw_nodes(&clip, &tf, pal);
        }
        if let Some(r) = sel_screen {
            let dash = Shape::dashed_line(
                &[r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()],
                Stroke::new(1.0, pal.selection),
                5.0,
                4.0,
            );
            clip.extend(dash);
            if self.tool == Tool::Select {
                for (h, p) in handle_positions(r) {
                    match h {
                        Handle::Rotate => {
                            clip.line_segment([pos2(r.center().x, r.top()), p], Stroke::new(1.0, pal.selection));
                            clip.circle_filled(p, HANDLE + 0.5, pal.panel);
                            clip.circle_stroke(p, HANDLE + 0.5, Stroke::new(1.5, pal.selection));
                        }
                        _ => {
                            let hr = egui::Rect::from_center_size(p, vec2(HANDLE * 2.0, HANDLE * 2.0));
                            clip.rect_filled(hr, 2.0, pal.panel);
                            clip.rect_stroke(hr, 2.0, Stroke::new(1.5, pal.selection), egui::StrokeKind::Middle);
                        }
                    }
                }
            }
        }

        self.canvas_interaction(&ctx, &resp, &tf, sel_screen, space, ppm);
        if !preview_active {
            self.draw_warp(&clip, &tf, pal);
            self.draw_tangent(&clip, &tf, pal);
            self.draw_cut_order(&clip, &tf, pal);
        }

        // Gummiband / Vorschau der neuen Form
        if let (Some(cur), true) = (resp.interact_pointer_pos(), resp.dragged_by(PointerButton::Primary)) {
            let create_end =
                matches!(self.drag, Drag::Create { .. }).then(|| self.snap_cursor(tf.to_doc(cur), SNAP_PX * ppm));
            match &self.drag {
                Drag::Band { start, .. } => {
                    let a = tf.to_screen(*start);
                    let r = egui::Rect::from_two_pos(a, cur);
                    let crossing = cur.x < a.x;
                    clip.rect_filled(r, 0.0, pal.selection.gamma_multiply(0.08));
                    if crossing {
                        let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                        clip.extend(Shape::dashed_line(&pts, Stroke::new(1.0, pal.selection), 4.0, 3.0));
                    } else {
                        clip.rect_stroke(r, 0.0, Stroke::new(1.0, pal.selection), egui::StrokeKind::Middle);
                    }
                }
                Drag::Create { tool: Tool::Measure, start } => {
                    draw_measure(&clip, &tf, pal, *start, create_end.unwrap_or(*start));
                }
                Drag::Create { tool, start } => {
                    let a = *start;
                    let b = create_end.unwrap_or(a);
                    let color = theme::layer_color(self.doc.layers[self.current_layer].color);
                    let stroke = Stroke::new(1.2, color);
                    let ghost = match tool {
                        Tool::Rect => VectorPath::rect(
                            a.x.min(b.x),
                            a.y.min(b.y),
                            (b.x - a.x).abs(),
                            (b.y - a.y).abs(),
                            self.tool_options.corner_radius,
                        ),
                        Tool::Ellipse => {
                            let r = DRect::from_points(a, b);
                            VectorPath::ellipse(r.center(), r.width() / 2.0, r.height() / 2.0)
                        }
                        Tool::Line => VectorPath::line(a, b),
                        Tool::Polygon => VectorPath::regular_polygon(a, a.distance(b), self.tool_options.polygon_sides),
                        Tool::Star => VectorPath::star(
                            a,
                            a.distance(b),
                            a.distance(b) * self.tool_options.star_inner,
                            self.tool_options.star_points,
                        ),
                        _ => VectorPath::default(),
                    };
                    for poly in ghost.flatten(&vt, 0.3) {
                        let pts: Vec<Pos2> = poly.points.iter().map(|p| p2(*p)).collect();
                        clip.add(outline(pts, poly.closed, stroke));
                    }
                    let size = DRect::from_points(a, b);
                    clip.text(
                        cur + vec2(14.0, 14.0),
                        egui::Align2::LEFT_TOP,
                        format!("{} × {}", crate::units::num(size.width(), 1), crate::units::len(size.height(), 1)),
                        egui::FontId::proportional(11.5),
                        pal.text,
                    );
                }
                _ => {}
            }
        }

        if self.tool == Tool::Measure
            && !matches!(self.drag, Drag::Create { .. })
            && let Some((a, b)) = self.measure
        {
            draw_measure(&clip, &tf, pal, a, b);
        }

        if self.tool == Tool::Trim
            && self.drag.is_idle()
            && let Some(cur) = self.view.cursor
        {
            if self.trim_hover.as_ref().is_none_or(|(p, rev, _)| *p != cur || *rev != self.revision) {
                let hit = self.trim_hit(cur, 6.0 * ppm);
                self.trim_hover = Some((cur, self.revision, hit));
            }
            if let Some((_, _, Some(hit))) = &self.trim_hover {
                let pts: Vec<Pos2> = hit.trim.removed.iter().map(|p| tf.to_screen(*p)).collect();
                clip.add(Shape::line(pts, Stroke::new(3.0, pal.danger)));
            }
        }

        if self.tool == Tool::Tabs
            && self.drag.is_idle()
            && let Some(cur) = self.view.cursor
        {
            if self.tab_hover.as_ref().is_none_or(|(p, rev, _)| *p != cur || *rev != self.revision) {
                let hit = self.tab_hit(cur, 6.0 * ppm);
                self.tab_hover = Some((cur, self.revision, hit));
            }
        } else {
            self.tab_hover = None;
        }
        if !preview_active {
            self.draw_tabs(&clip, &tf, pal);
        }

        if let Some(hint) = &self.snap_hint {
            draw_snap_hint(&clip, &tf, work, pal, hint);
        }

        self.draw_rulers(&painter, rect, work, &tf, pal);
        self.textures.end_frame();
        let alive: Vec<ObjectId> = self.doc.objects.iter().map(|o| o.id).collect();
        if self.geom.map.len() > alive.len() + 64 {
            self.geom.retain(|id| alive.contains(id));
        }
    }

    fn canvas_interaction(
        &mut self,
        ctx: &egui::Context,
        resp: &egui::Response,
        tf: &ViewTf,
        sel_screen: Option<egui::Rect>,
        space: bool,
        ppm: f64,
    ) {
        let (shift, ctrl) = ctx.input(|i| (i.modifiers.shift, i.modifiers.command));
        let tol = 6.0 * ppm;
        let snap_tol = SNAP_PX * ppm;
        if self.tool == Tool::Node {
            self.node_interaction(ctx, resp, tf, space, tol, snap_tol);
            return;
        }
        if self.warp_interaction(ctx, resp, tf, space) {
            return;
        }
        if self.tangent_interaction(ctx, resp, tf, space) {
            return;
        }
        if self.cut_order_interaction(ctx, resp, tf, space, tol) {
            return;
        }
        // Drucken & Schneiden: Marke per Klick setzen (Entwurfsmarken fangen an Mitten und Knoten)
        if let Some(pick) = self.print_cut.picking {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.print_cut.picking = None;
                return;
            }
            let design = matches!(pick, crate::print_cut::Pick::Design(_));
            if let Some(hover) = resp.hover_pos().filter(|_| !space) {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
                if design {
                    self.snap_cursor(tf.to_doc(hover), snap_tol);
                }
            }
            if resp.clicked_by(PointerButton::Primary)
                && let Some(p) = resp.interact_pointer_pos()
            {
                let p = if design { self.snap_cursor(tf.to_doc(p), snap_tol) } else { tf.to_doc(p) };
                self.print_cut.set(pick, p);
                self.snap_hint = None;
            }
            return;
        }
        // Laser per Klick verfahren: Fadenkreuz, Klick fährt den Laser dorthin, Esc beendet
        if self.move_by_click {
            if resp.hover_pos().is_some() && !space {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
            }
            if resp.clicked_by(PointerButton::Primary)
                && !space
                && let Some(p) = resp.interact_pointer_pos()
            {
                self.move_laser_to_point(tf.to_doc(p));
            }
            if !resp.secondary_clicked() {
                return;
            }
        }
        // Fangpunkt schon vor dem Zeichnen anzeigen
        if self.tool != Tool::Select
            && self.drag.is_idle()
            && !space
            && let Some(hover) = resp.hover_pos()
        {
            self.snap_cursor(tf.to_doc(hover), snap_tol);
        }

        // Mauszeiger über Griffen
        if let (Some(hover), Some(r), Tool::Select, true) =
            (resp.hover_pos(), sel_screen, self.tool, self.drag.is_idle())
            && let Some((h, _)) = handle_positions(r).into_iter().find(|(_, p)| p.distance(hover) <= HANDLE + 3.0)
        {
            ctx.set_cursor_icon(match h {
                Handle::Corner(0) | Handle::Corner(2) => CursorIcon::ResizeNwSe,
                Handle::Corner(_) => CursorIcon::ResizeNeSw,
                Handle::Edge(0) | Handle::Edge(2) => CursorIcon::ResizeVertical,
                Handle::Edge(_) => CursorIcon::ResizeHorizontal,
                Handle::Rotate => CursorIcon::Alias,
            });
        }
        if self.tool != Tool::Select && resp.hovered() && !space {
            ctx.set_cursor_icon(if self.tool == Tool::Text { CursorIcon::Text } else { CursorIcon::Crosshair });
        }

        if resp.drag_started_by(PointerButton::Primary) && !space && !self.preview.active {
            let press = ctx.input(|i| i.pointer.press_origin()).unwrap_or_default();
            let start = tf.to_doc(press);
            self.drag = match self.tool {
                Tool::Select => {
                    let handle = sel_screen.and_then(|r| {
                        handle_positions(r).into_iter().find(|(_, p)| p.distance(press) <= HANDLE + 3.0).map(|(h, _)| h)
                    });
                    if let Some(h) = handle {
                        let bounds = self.selection_bounds();
                        let originals = self.originals();
                        self.checkpoint();
                        match h {
                            Handle::Rotate => {
                                let c = bounds.center();
                                Drag::Rotate { center: c, start_angle: (start.y - c.y).atan2(start.x - c.x), originals }
                            }
                            _ => Drag::Scale { handle: h, bounds, originals },
                        }
                    } else if let Some(id) = self.hit_test(start, tol) {
                        if !self.selection.contains(&id) {
                            let group = self.doc.expand_groups(&[id]);
                            if shift {
                                self.selection.extend(group);
                            } else {
                                self.selection = group;
                            }
                        }
                        let originals = self.originals();
                        let bounds = self.selection_bounds();
                        let targets = self.snap_targets_except(&self.selection);
                        self.checkpoint();
                        Drag::Move { start, originals, bounds, targets }
                    } else {
                        Drag::Band { start, additive: shift }
                    }
                }
                Tool::Text | Tool::Barcode | Tool::Trim | Tool::Tabs => Drag::None,
                t => Drag::Create { tool: t, start: self.snap_cursor(start, snap_tol) },
            };
        } else if resp.drag_started_by(PointerButton::Middle) {
            self.drag = Drag::Pan;
        }

        if resp.dragged_by(PointerButton::Primary)
            && !space
            && let Some(cur) = resp.interact_pointer_pos()
        {
            let p = tf.to_doc(cur);
            match std::mem::replace(&mut self.drag, Drag::None) {
                Drag::Move { start, originals, bounds, targets } => {
                    let mut d = p - start;
                    let mut snapped = false;
                    if shift {
                        if d.x.abs() > d.y.abs() { d.y = 0.0 } else { d.x = 0.0 }
                    } else if self.settings.snap_to_objects && !self.snapping_suspended() {
                        let moved = DRect::new(bounds.min + d, bounds.max + d);
                        if let Some((corr, hint)) = targets.snap_rect(&moved, snap_tol) {
                            d += corr;
                            self.snap_hint = Some(hint);
                            snapped = true;
                        }
                    }
                    if !snapped {
                        d = self.snap(d);
                    }
                    self.apply_originals(&originals, &Affine::translate(d.x, d.y));
                    ctx.set_cursor_icon(CursorIcon::Move);
                    self.drag = Drag::Move { start, originals, bounds, targets };
                }
                Drag::Scale { handle, bounds, originals } => {
                    let (moving, anchor) = match handle {
                        Handle::Corner(0) => (bounds.min, bounds.max),
                        Handle::Corner(1) => {
                            (Point::new(bounds.max.x, bounds.min.y), Point::new(bounds.min.x, bounds.max.y))
                        }
                        Handle::Corner(2) => (bounds.max, bounds.min),
                        Handle::Corner(_) => {
                            (Point::new(bounds.min.x, bounds.max.y), Point::new(bounds.max.x, bounds.min.y))
                        }
                        Handle::Edge(0) => (bounds.min, bounds.max),
                        Handle::Edge(1) => (bounds.max, bounds.min),
                        Handle::Edge(2) => (bounds.max, bounds.min),
                        Handle::Edge(_) => (bounds.min, bounds.max),
                        Handle::Rotate => (bounds.max, bounds.min),
                    };
                    let fx = |p: f64, m: f64, a: f64| if (m - a).abs() < 1e-9 { 1.0 } else { (p - a) / (m - a) };
                    let mut sx = fx(p.x, moving.x, anchor.x);
                    let mut sy = fx(p.y, moving.y, anchor.y);
                    match handle {
                        Handle::Edge(0) | Handle::Edge(2) => sx = 1.0,
                        Handle::Edge(_) => sy = 1.0,
                        _ if !shift && self.lock_ratio => {
                            let s = if (sx - 1.0).abs() > (sy - 1.0).abs() { sx } else { sy };
                            sx = s;
                            sy = s;
                        }
                        _ => {}
                    }
                    let clamp = |s: f64| {
                        if s.abs() < 0.005 { 0.005_f64.copysign(if s == 0.0 { 1.0 } else { s }) } else { s }
                    };
                    self.apply_originals(&originals, &Affine::scale_about(clamp(sx), clamp(sy), anchor));
                    self.drag = Drag::Scale { handle, bounds, originals };
                }
                Drag::Rotate { center, start_angle, originals } => {
                    let mut a = (p.y - center.y).atan2(p.x - center.x) - start_angle;
                    if shift {
                        a = snap_angle(a, 15.0);
                    }
                    self.apply_originals(&originals, &Affine::rotate_about(a, center));
                    ctx.set_cursor_icon(CursorIcon::Alias);
                    self.drag = Drag::Rotate { center, start_angle, originals };
                }
                other => self.drag = other,
            }
        }

        if resp.drag_stopped() {
            let end = resp.interact_pointer_pos().map(|p| tf.to_doc(p));
            match std::mem::replace(&mut self.drag, Drag::None) {
                Drag::Move { .. }
                | Drag::Scale { .. }
                | Drag::Rotate { .. }
                | Drag::NodeMove { .. }
                | Drag::NodeHandle { .. } => {
                    self.history.discard_if_unchanged(&self.doc);
                    self.mark_changed();
                }
                Drag::Band { start, additive } => {
                    if let Some(end) = end {
                        let band = DRect::from_points(start, end);
                        let crossing = end.x < start.x;
                        let mut hits: Vec<ObjectId> = self
                            .doc
                            .objects
                            .iter()
                            .filter(|o| self.doc.layers[o.layer].selectable())
                            .filter(|o| {
                                let b = o.bounds();
                                if crossing { band.intersects(&b) } else { band.contains_rect(&b) }
                            })
                            .map(|o| o.id)
                            .collect();
                        hits = self.doc.expand_groups(&hits);
                        if additive {
                            for h in hits {
                                if !self.selection.contains(&h) {
                                    self.selection.push(h);
                                }
                            }
                        } else {
                            self.selection = hits;
                        }
                    }
                }
                Drag::Create { tool: Tool::Measure, start } => {
                    self.measure = end.map(|end| (start, self.snap_cursor(end, snap_tol)));
                }
                Drag::Create { tool, start } => {
                    if let Some(end) = end {
                        let end = self.snap_cursor(end, snap_tol);
                        self.create_shape(tool, start, end, shift);
                    }
                }
                Drag::Pan | Drag::None => {}
            }
        }

        if resp.clicked()
            && !self.preview.active
            && let Some(pos) = resp.interact_pointer_pos()
        {
            let p = tf.to_doc(pos);
            // Doppelklick auf einen Text öffnet ihn zum Bearbeiten
            if self.tool == Tool::Select
                && resp.double_clicked()
                && let Some(id) = self.hit_test(p, tol)
                && self.open_text_edit(id)
            {
                self.selection = vec![id];
                return;
            }
            match self.tool {
                Tool::Select => match self.hit_test(p, tol) {
                    Some(id) => {
                        let group = self.doc.expand_groups(&[id]);
                        if shift || ctrl {
                            if self.selection.contains(&id) {
                                self.selection.retain(|s| !group.contains(s));
                            } else {
                                self.selection.extend(group);
                            }
                        } else {
                            self.selection = group;
                        }
                        if let Some(o) = self.doc.get(id) {
                            self.current_layer = o.layer;
                        }
                    }
                    None => {
                        if !shift {
                            self.selection.clear();
                        }
                    }
                },
                Tool::Text => {
                    let at = self.snap_cursor(p, snap_tol);
                    self.open_text_new(at);
                }
                Tool::Barcode => {
                    let at = self.snap_cursor(p, snap_tol);
                    self.open_barcode_new(at);
                }
                Tool::Measure => self.measure = None,
                Tool::Trim => {
                    if let Some(hit) = self.trim_hit(p, tol) {
                        self.apply_trim(hit);
                    }
                }
                Tool::Tabs => {
                    if let Some(hit) = self.tab_hit(p, tol) {
                        self.apply_tab_hit(hit);
                    }
                }
                _ => {}
            }
        }

        if resp.secondary_clicked()
            && let Some(pos) = resp.interact_pointer_pos()
        {
            self.context_pos = Some(tf.to_doc(pos));
        }
        resp.context_menu(|ui| {
            let has = !self.selection.is_empty();
            use egui_phosphor::regular as i;
            let blocker = self.jog_to_doc_blocker();
            let r = ui.add_enabled(
                blocker.is_none() && self.context_pos.is_some(),
                egui::Button::new(trs(&format!("{} Laser hierher fahren", i::CROSSHAIR))),
            );
            if let Some(why) = blocker {
                r.on_disabled_hover_text(tr(why));
            } else if r.clicked() {
                if let Some(p) = self.context_pos {
                    self.move_laser_to_point(p);
                }
                ui.close();
            }
            ui.separator();
            if ui.add_enabled(has, egui::Button::new(trs(&format!("{} Duplizieren", i::COPY)))).clicked() {
                self.duplicate();
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new(trs(&format!("{} Löschen", i::TRASH)))).clicked() {
                self.delete_selection();
                ui.close();
            }
            ui.separator();
            if ui
                .add_enabled(self.selection.len() > 1, egui::Button::new(trs(&format!("{} Gruppieren", i::SELECTION))))
                .clicked()
            {
                self.group();
                ui.close();
            }
            if ui
                .add_enabled(has, egui::Button::new(trs(&format!("{} Gruppierung lösen", i::SELECTION_SLASH))))
                .clicked()
            {
                self.ungroup();
                ui.close();
            }
            if let Some(id) = self.selected_text() {
                let barcode = self.doc.get(id).and_then(|o| o.text.as_ref()).is_some_and(|t| t.barcode.is_some());
                let label = if barcode {
                    trs(&format!("{} Code bearbeiten…", i::QR_CODE))
                } else {
                    trs(&format!("{} Text bearbeiten…", i::TEXT_T))
                };
                if ui.button(label).clicked() {
                    self.open_text_edit(id);
                    ui.close();
                }
                if ui.button(trs(&format!("{} In Kurven umwandeln", i::BEZIER_CURVE))).clicked() {
                    crate::text_tool::text_to_curves(self);
                    ui.close();
                }
            }
            if self.selection.iter().any(|id| self.doc.get(*id).is_some_and(|o| o.is_image()))
                && ui.button(trs(&format!("{} Bild nachzeichnen…", i::SCAN))).clicked()
            {
                self.open_trace();
                ui.close();
            }
            if self.selection.iter().any(|id| self.doc.get(*id).is_some_and(|o| o.is_image()))
                && ui
                    .button(trs(&format!("{} Bearbeitetes Bild speichern…", i::FLOPPY_DISK)))
                    .on_hover_text(tr("Das Bild so speichern, wie es graviert wird – mit den Werten seiner Ebene"))
                    .clicked()
            {
                self.export_processed_image();
                ui.close();
            }
            if self.can_clip_image() && ui.button(trs(&format!("{} Bild mit Form zuschneiden", i::CROP))).clicked() {
                self.clip_image_to_shapes();
                ui.close();
            }
            if self.selected_clipped_image().is_some()
                && ui.button(trs(&format!("{} Zuschnitt aufheben", i::CORNERS_OUT))).clicked()
            {
                self.remove_image_clip();
                ui.close();
            }
            ui.separator();
            if ui
                .add_enabled(has, egui::Button::new(trs(&format!("{} Horizontal spiegeln", i::FLIP_HORIZONTAL))))
                .clicked()
            {
                self.mirror(true);
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new(trs(&format!("{} Vertikal spiegeln", i::FLIP_VERTICAL)))).clicked()
            {
                self.mirror(false);
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new(trs(&format!("{} 90° drehen", i::ARROW_CLOCKWISE)))).clicked() {
                self.rotate_selection(90.0);
                ui.close();
            }
            if ui
                .add_enabled(has, egui::Button::new(trs(&format!("{} Auf Arbeitsfläche zentrieren", i::CROSSHAIR))))
                .clicked()
            {
                self.center_on_bed();
                ui.close();
            }
        });
    }

    /// Zeichnet den Werkzeugweg eines Jobs bis `progress` (0…1). Mit `layer_colors` erscheinen Linien in
    /// der Farbe ihrer Ebene, sonst in Brennfarbe (z. B. Materialtest, dessen Felder keine Ebenen sind).
    #[allow(clippy::too_many_arguments)]
    fn draw_job(
        &self,
        painter: &egui::Painter,
        tf: &ViewTf,
        pal: &theme::Palette,
        dark: bool,
        job: &Job,
        progress: f32,
        textures: &[TextureId],
        layer_colors: bool,
    ) {
        let burn = if dark { Color32::from_rgb(255, 196, 120) } else { Color32::from_rgb(40, 30, 25) };
        let total: usize = job.toolpath.op_count();
        let limit = if progress >= 0.999 { usize::MAX } else { (progress as f64 * total as f64) as usize };

        let mut count = 0usize;
        let mut cur = job.start;
        let mut cut: Vec<Pos2> = Vec::new();
        let mut cut_color = burn;
        let show_travel = self.settings.show_travel;
        let mut travel_shapes: Vec<Shape> = Vec::new();
        let flush = |cut: &mut Vec<Pos2>, color: Color32| {
            if cut.len() >= 2 {
                painter.add(Shape::line(std::mem::take(cut), Stroke::new(1.3, color)));
            }
            cut.clear();
        };
        'outer: for block in &job.toolpath.blocks {
            let layer_color = match self.doc.layers.get(block.layer) {
                Some(l) if layer_colors => theme::layer_color(l.color),
                _ => burn,
            };
            if block.kind == BlockKind::Raster {
                flush(&mut cut, cut_color);
                if count >= limit {
                    break;
                }
                if let (Some(idx), true) = (block.raster, block.pass == 0) {
                    let r = &job.toolpath.rasters[idx].result;
                    let r0 = r.origin;
                    let r1 = Point::new(r0.x + r.cols as f64 * r.dx, r0.y + r.rows as f64 * r.dy);
                    let c = [
                        tf.to_screen(r0),
                        tf.to_screen(Point::new(r1.x, r0.y)),
                        tf.to_screen(r1),
                        tf.to_screen(Point::new(r0.x, r1.y)),
                    ];
                    if let Some(&tex) = textures.get(idx) {
                        textured_quad(painter, tex, c, burn);
                    }
                }
                if let Some(first) = block.ops.first()
                    && show_travel
                {
                    travel_shapes.push(Shape::line_segment(
                        [tf.to_screen(cur), tf.to_screen(first.target())],
                        Stroke::new(1.0, pal.travel),
                    ));
                }
                count += block.ops.len();
                if let Some(last) = block.ops.last() {
                    cur = last.target();
                }
                continue;
            }
            cut_color = if block.kind == BlockKind::Line { layer_color } else { burn };
            for op in &block.ops {
                if count >= limit {
                    flush(&mut cut, cut_color);
                    break 'outer;
                }
                count += 1;
                match *op {
                    Op::Move { to, power } if power > 0.0 => {
                        if cut.is_empty() {
                            cut.push(tf.to_screen(cur));
                        }
                        cut.push(tf.to_screen(to));
                    }
                    _ => {
                        flush(&mut cut, cut_color);
                        let to = op.target();
                        if show_travel && matches!(op, Op::Rapid(_)) {
                            travel_shapes.push(Shape::line_segment(
                                [tf.to_screen(cur), tf.to_screen(to)],
                                Stroke::new(1.0, pal.travel),
                            ));
                        }
                    }
                }
                cur = op.target();
            }
            flush(&mut cut, cut_color);
        }
        flush(&mut cut, cut_color);
        painter.extend(travel_shapes);
        if limit != usize::MAX {
            let p = tf.to_screen(cur);
            painter.circle_filled(p, 4.0, pal.danger);
        }
        // Job-Rahmen
        let r = tf.rect(&job.design_bounds);
        painter.rect_stroke(r, 0.0, Stroke::new(1.0, pal.accent.gamma_multiply(0.6)), egui::StrokeKind::Outside);
    }

    fn draw_rulers(
        &self,
        painter: &egui::Painter,
        rect: egui::Rect,
        work: egui::Rect,
        tf: &ViewTf,
        pal: &theme::Palette,
    ) {
        let top = egui::Rect::from_min_max(pos2(work.left(), rect.top()), pos2(rect.right(), work.top()));
        let left = egui::Rect::from_min_max(pos2(rect.left(), work.top()), pos2(work.left(), rect.bottom()));
        painter.rect_filled(top, 0.0, pal.ruler);
        painter.rect_filled(left, 0.0, pal.ruler);
        painter.rect_filled(egui::Rect::from_min_max(rect.min, work.min), 0.0, pal.ruler);
        painter.line_segment([top.left_bottom(), top.right_bottom()], Stroke::new(1.0, pal.border));
        painter.line_segment([left.right_top(), left.right_bottom()], Stroke::new(1.0, pal.border));
        let profile = &self.settings.profile;
        let step = crate::units::nice_step(60.0 / tf.zoom as f64);
        let parts = crate::units::subdivisions();
        let sub = step / parts as f64;
        let (flip_x, flip_y) = axis_flips(profile);
        let font = egui::FontId::proportional(10.0);
        let text_color = pal.text_weak;
        let tick = Stroke::new(1.0, pal.text_weak.gamma_multiply(0.6));
        let visible = DRect::from_points(tf.to_doc(work.min), tf.to_doc(work.max));
        let fmt = |v: f64| crate::units::trim(v / crate::units::per_unit(), 2);

        let top_clip = painter.with_clip_rect(top);
        for (i, x) in machine_ticks(visible.min.x - sub, visible.max.x + sub, sub, &flip_x) {
            let sx = tf.to_screen(Point::new(x, 0.0)).x;
            let is_major = i.rem_euclid(parts) == 0;
            let h = if is_major { 9.0 } else { 4.0 };
            top_clip.line_segment([pos2(sx, top.bottom() - h), pos2(sx, top.bottom())], tick);
            if is_major {
                top_clip.text(
                    pos2(sx + 3.0, top.top() + 2.0),
                    egui::Align2::LEFT_TOP,
                    fmt(i as f64 * sub),
                    font.clone(),
                    text_color,
                );
            }
        }
        let left_clip = painter.with_clip_rect(left);
        for (j, y) in machine_ticks(visible.min.y - sub, visible.max.y + sub, sub, &flip_y) {
            let sy = tf.to_screen(Point::new(0.0, y)).y;
            let is_major = j.rem_euclid(parts) == 0;
            let w = if is_major { 9.0 } else { 4.0 };
            left_clip.line_segment([pos2(left.right() - w, sy), pos2(left.right(), sy)], tick);
            if is_major {
                left_clip.text(
                    pos2(left.left() + 2.0, sy + 2.0),
                    egui::Align2::LEFT_TOP,
                    fmt(j as f64 * sub),
                    font.clone(),
                    text_color,
                );
            }
        }
        // Mausposition in den Linealen
        if let Some(c) = self.view.cursor {
            let s = tf.to_screen(c);
            painter.line_segment([pos2(s.x, top.top()), pos2(s.x, top.bottom())], Stroke::new(1.0, pal.accent));
            painter.line_segment([pos2(left.left(), s.y), pos2(left.right(), s.y)], Stroke::new(1.0, pal.accent));
        }
    }
}

/// Dokument- ↔ Maschinenkoordinate je Achse (die Abbildung ist ihre eigene Umkehrung).
fn axis_flips(profile: &vl_cam::machine::MachineProfile) -> (impl Fn(f64) -> f64 + '_, impl Fn(f64) -> f64 + '_) {
    (move |x| profile.doc_to_machine(Point::new(x, 0.0)).x, move |y| profile.doc_to_machine(Point::new(0.0, y)).y)
}

/// Vielfache von `step` in Maschinenkoordinaten zwischen den Dokumentwerten `a` und `b`, als (Nummer, Dokumentwert);
/// so liegen Raster und Lineal auch bei gespiegelten Achsen und Zoll auf runden Maschinenwerten.
fn machine_ticks(a: f64, b: f64, step: f64, flip: &impl Fn(f64) -> f64) -> impl Iterator<Item = (i64, f64)> + '_ {
    let (p, q) = (flip(a), flip(b));
    let (i0, i1) = ((p.min(q) / step).ceil() as i64, (p.max(q) / step).floor() as i64);
    (i0..=i1).map(move |i| (i, flip(i as f64 * step)))
}

/// Abstand, Achsabstände und Winkel einer Messstrecke (Winkel gegen den Uhrzeigersinn wie auf dem Bildschirm).
pub fn measure_text(a: Point, b: Point) -> String {
    let d = b - a;
    let angle = (-d.y).atan2(d.x).to_degrees();
    let n = |v: f64| crate::units::num(v, 2);
    format!("{} · ΔX {} · ΔY {} · {angle:.1}°", crate::units::len(d.length(), 2), n(d.x.abs()), n(d.y.abs()))
}

/// Messstrecke mit Achsabständen (gestrichelt) und Beschriftung.
fn draw_measure(painter: &egui::Painter, tf: &ViewTf, pal: &theme::Palette, a: Point, b: Point) {
    let (sa, sb) = (tf.to_screen(a), tf.to_screen(b));
    let corner = pos2(sb.x, sa.y);
    let weak = Stroke::new(1.0, pal.text_weak);
    painter.extend(Shape::dashed_line(&[sa, corner, sb], weak, 4.0, 3.0));
    let stroke = Stroke::new(1.5, pal.warning);
    painter.line_segment([sa, sb], stroke);
    for p in [sa, sb] {
        painter.circle_filled(p, 3.0, pal.warning);
    }
    let text = measure_text(a, b);
    let font = egui::FontId::proportional(12.0);
    let galley = painter.layout_no_wrap(text, font, pal.text);
    let at = sb + vec2(12.0, 12.0);
    let bg = egui::Rect::from_min_size(at, galley.size()).expand(4.0);
    painter.rect_filled(bg, 4.0, pal.panel.gamma_multiply(0.92));
    painter.galley(at, galley, pal.text);
}

/// Fangpunkt bzw. Ausrichtungslinien anzeigen.
fn draw_snap_hint(painter: &egui::Painter, tf: &ViewTf, work: egui::Rect, pal: &theme::Palette, hint: &SnapHint) {
    let color = Color32::from_rgb(236, 72, 153);
    for g in &hint.guides {
        let (a, b) = match *g {
            Guide::Vertical(x) => {
                let s = tf.to_screen(Point::new(x, 0.0)).x;
                (pos2(s, work.top()), pos2(s, work.bottom()))
            }
            Guide::Horizontal(y) => {
                let s = tf.to_screen(Point::new(0.0, y)).y;
                (pos2(work.left(), s), pos2(work.right(), s))
            }
        };
        painter.extend(Shape::dashed_line(&[a, b], Stroke::new(1.0, color), 6.0, 4.0));
    }
    if let Some((p, kind)) = hint.point {
        let s = tf.to_screen(p);
        let d = 6.0;
        let diamond = vec![s + vec2(0.0, -d), s + vec2(d, 0.0), s + vec2(0.0, d), s + vec2(-d, 0.0)];
        painter.add(Shape::convex_polygon(diamond, color.gamma_multiply(0.25), Stroke::new(1.5, color)));
        painter.text(
            s + vec2(9.0, -9.0),
            egui::Align2::LEFT_BOTTOM,
            tr(kind.label()),
            egui::FontId::proportional(11.0),
            pal.text,
        );
    }
}
