//! Emojis in colour, drawn the way the device draws them.
//!
//! egui draws text from black-and-white outlines only, and its own emoji font is small
//! and old, so newer emojis showed as empty boxes. This reads the device's colour emoji
//! font (Segoe UI Emoji on Windows, Noto Color Emoji on Android and Linux), adds it to
//! egui's fonts as the last fallback (so every emoji gets the right width), and at the end
//! of each frame swaps each emoji in the text for a small colour picture of it, made from
//! that font: from its colour layers (Windows' COLR fonts) or the pictures stored in it
//! (Android's and Linux's CBDT fonts). Sequences such as flags, skin tones and families
//! use the font's ligatures, as other apps show them.
//!
//! Only emojis that are emojis by default (😀 📍) or asked for with U+FE0F turn colour;
//! symbols RustDo uses as icons (✖ ☰ ⚙ ✔) stay plain text.
//!
//! The web version keeps egui's own emojis (a browser doesn't hand out its fonts' files).
#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use eframe::egui::{self, epaint, Color32, Pos2, Rect, Shape, Vec2};
use epaint::text::Galley;
use ttf_parser::{Face, GlyphId};

/// Picture size for emojis drawn from colour layers (pixels; scaled down on screen).
const COLR_SIZE: u32 = 96;
/// The size asked for from fonts holding pictures (the nearest one stored is used).
const BITMAP_PPEM: u16 = 128;

struct Emoji {
    face: Face<'static>,
    cache: Mutex<Cache>,
}

#[derive(Default)]
struct Cache {
    /// Each emoji's picture (by its glyph in the font), or None if it has none.
    pictures: HashMap<u16, Option<(egui::TextureHandle, Vec2)>>,
    /// Each text seen lately: its emojis, worked out once.
    galleys: HashMap<usize, Seen>,
}

struct Seen {
    galley: Arc<Galley>,
    /// The text without its black-and-white emojis, and where the colour ones go.
    out: Option<Swapped>,
    pass: u64,
}

/// A text without its black-and-white emojis, and where the colour ones go.
type Swapped = (Arc<Galley>, Vec<(Rect, egui::TextureId)>);
type Textures = Arc<epaint::mutex::RwLock<epaint::TextureManager>>;

static EMOJI: OnceLock<Emoji> = OnceLock::new();

/// Starts reading the device's emoji font in the background; once it's in, emojis turn
/// colour. Does nothing where there's none (the web).
pub fn install(ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let Some((path, index)) = find_font() else { return };
            let Ok(bytes) = std::fs::read(&path) else { return };
            let data: &'static [u8] = Box::leak(bytes.into_boxed_slice());
            let Ok(face) = Face::parse(data, index) else { return };
            let t = face.tables();
            if t.colr.is_none() && t.cbdt.is_none() && t.sbix.is_none() {
                return;
            }
            if EMOJI.set(Emoji { face, cache: Mutex::default() }).is_err() {
                return;
            }
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert("device-emoji".into(), Arc::new(egui::FontData { font: std::borrow::Cow::Borrowed(data), index, tweak: Default::default() }));
            fonts.font_data.insert("emoji-marks".into(), Arc::new(egui::FontData::from_owned(marks_font())));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                let list = fonts.families.entry(family).or_default();
                // Right after the main font (which sets the line height), before egui's
                // black-and-white emoji font, which draws these marks as wide boxes.
                list.insert(list.len().min(1), "emoji-marks".into());
                list.push("device-emoji".into());
            }
            ctx.set_fonts(fonts);
            ctx.on_end_pass("rustdo_emoji", Arc::new(end_pass));
            ctx.request_repaint();
        });
    }
    #[cfg(target_arch = "wasm32")]
    let _ = ctx;
}

/// True once the device's colour emojis are in use.
pub fn active() -> bool {
    EMOJI.get().is_some()
}

/// Where the device keeps its colour emoji font (and which face in it).
#[cfg(not(target_arch = "wasm32"))]
fn find_font() -> Option<(PathBuf, u32)> {
    #[cfg(windows)]
    {
        let windir = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        let path = windir.join("Fonts").join("seguiemj.ttf");
        return path.exists().then_some((path, 0));
    }
    #[cfg(target_os = "android")]
    {
        // Newer emojis arrive as font updates (when readable), then the system's own.
        let dirs = ["/data/fonts/files", "/system/fonts", "/product/fonts"];
        return search(&dirs.map(PathBuf::from), 2).map(|p| (p, 0));
    }
    #[cfg(all(unix, not(target_os = "android")))]
    {
        let mut dirs = vec![PathBuf::from("/usr/share/fonts"), PathBuf::from("/usr/local/share/fonts")];
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            dirs.push(std::env::var_os("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from).join("fonts"));
            dirs.push(home.join(".fonts"));
        }
        return search(&dirs, 4).map(|p| (p, 0));
    }
    #[allow(unreachable_code)]
    None
}

/// The best colour emoji font file in `dirs` (looking `depth` folders deep).
#[cfg(all(not(target_arch = "wasm32"), not(windows)))]
fn search(dirs: &[PathBuf], depth: u32) -> Option<PathBuf> {
    fn walk(dir: &std::path::Path, depth: u32, found: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if depth > 0 {
                    walk(&path, depth - 1, found);
                }
            } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ttf")) {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    for dir in dirs {
        walk(dir, depth, &mut found);
    }
    // Noto Color Emoji first (its flags-only sibling doesn't count), then any other.
    let name = |p: &PathBuf| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let rank = |p: &PathBuf| {
        let n = name(p);
        if n.contains("flags") {
            None
        } else if n == "notocoloremoji.ttf" {
            Some(0)
        } else if n.contains("coloremoji") {
            Some(1)
        } else if n.contains("emoji") && !n.contains("notoemoji") {
            Some(2)
        } else {
            None
        }
    };
    found.into_iter().filter_map(|p| rank(&p).map(|r| (r, p))).min_by_key(|(r, _)| *r).map(|(_, p)| p)
}

// ------------------------------------------------------------------ the frame's text

/// At the end of each frame: the emojis in all text shapes turn colour.
fn end_pass(ctx: &egui::Context) {
    let Some(emoji) = EMOJI.get() else { return };
    let pass = ctx.cumulative_pass_nr();
    let textures = ctx.tex_manager();
    let mut layers: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().collect());
    if !layers.contains(&egui::LayerId::background()) {
        layers.push(egui::LayerId::background());
    }
    let Ok(mut cache) = emoji.cache.lock() else { return };
    ctx.graphics_mut(|graphics| {
        for layer in layers {
            let Some(list) = graphics.get_mut(layer) else { continue };
            let n = list.all_entries().len();
            for i in 0..n {
                list.mutate_shape(egui::layers::ShapeIdx(i), |clipped| {
                    swap_shape(emoji, &mut cache, &textures, pass, &mut clipped.shape);
                });
            }
        }
    });
    // Forget texts not shown for a while.
    cache.galleys.retain(|_, seen| seen.pass + 120 > pass);
}

fn swap_shape(emoji: &'static Emoji, cache: &mut Cache, textures: &Textures, pass: u64, shape: &mut Shape) {
    match shape {
        Shape::Vec(shapes) => {
            for s in shapes {
                swap_shape(emoji, cache, textures, pass, s);
            }
        }
        Shape::Text(text) => {
            if text.galley.job.text.is_ascii() {
                return;
            }
            let key = Arc::as_ptr(&text.galley) as usize;
            let fresh = cache.galleys.get(&key).is_none_or(|seen| !Arc::ptr_eq(&seen.galley, &text.galley));
            if fresh {
                let out = emoji.colour(cache, textures, &text.galley);
                cache.galleys.insert(key, Seen { galley: text.galley.clone(), out, pass });
            }
            let Some(seen) = cache.galleys.get_mut(&key) else { return };
            seen.pass = pass;
            let Some((galley, pictures)) = &seen.out else { return };
            let tint = Color32::WHITE.gamma_multiply(text.opacity_factor);
            let mut shapes = Vec::with_capacity(pictures.len() + 1);
            let mut plain = text.clone();
            plain.galley = galley.clone();
            shapes.push(Shape::Text(plain));
            for (rect, texture) in pictures {
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                shapes.push(Shape::image(*texture, rect.translate(text.pos.to_vec2()), uv, tint));
            }
            *shape = Shape::Vec(shapes);
        }
        _ => {}
    }
}

impl Emoji {
    /// The galley's emojis: the galley without its black-and-white ones, and where to put
    /// each colour picture (relative to the galley). None if there are none.
    fn colour(&'static self, cache: &mut Cache, textures: &Textures, galley: &Arc<Galley>) -> Option<Swapped> {
        let mut plain: Option<Galley> = None;
        let mut pictures = Vec::new();
        for (r, row) in galley.rows.iter().enumerate() {
            let chars: Vec<char> = row.glyphs.iter().map(|g| g.chr).collect();
            let drawn: Vec<bool> = row.glyphs.iter().map(|g| !g.uv_rect.is_nothing()).collect();
            let mut i = 0;
            while i < chars.len() {
                let Some((len, glyph)) = self.cluster(&chars, i, drawn[i]) else {
                    i += 1;
                    continue;
                };
                if let Some((texture, aspect)) = self.picture(cache, textures, glyph) {
                    let first = &row.glyphs[i];
                    let size = galley.job.sections.get(first.section_index as usize).map_or(14.0, |s| s.format.font_id.size);
                    let h = (size * 1.15).min(first.font_height.max(size));
                    let w = h * aspect;
                    // In the middle of the room its characters take (a flag's two letters,
                    // a family's three people).
                    let last = &row.glyphs[i + len - 1];
                    let center = Pos2::new((first.pos.x + last.pos.x + last.advance_width) / 2.0, first.logical_rect().center().y);
                    pictures.push((Rect::from_center_size(center, Vec2::new(w, h)), texture));
                    // Hide what egui drew for them (its black-and-white emoji).
                    let plain = plain.get_or_insert_with(|| (**galley).clone());
                    let visuals = &mut plain.rows[r].visuals;
                    for k in i..i + len {
                        if !drawn[k] {
                            continue;
                        }
                        let before = drawn[..k].iter().filter(|d| **d).count();
                        let start = visuals.glyph_vertex_range.start + 4 * before;
                        if start + 4 <= visuals.mesh.vertices.len() {
                            let at = visuals.mesh.vertices[start].pos;
                            for v in &mut visuals.mesh.vertices[start..start + 4] {
                                v.pos = at;
                            }
                        }
                    }
                }
                i += len;
            }
        }
        if pictures.is_empty() {
            return None;
        }
        let plain = plain.map_or_else(|| galley.clone(), Arc::new);
        Some((plain, pictures))
    }

    /// The emoji starting at `chars[i]`, if it should be in colour: how many characters it
    /// takes and the font's glyph for it (a ligature for sequences).
    fn cluster(&self, chars: &[char], i: usize, drawn: bool) -> Option<(usize, GlyphId)> {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if next == Some(TEXT_STYLE) || c.is_ascii() && next != Some(EMOJI_STYLE) && next != Some(KEYCAP) {
            return None;
        }
        let glyph = self.face.glyph_index(c)?;
        // Emojis by default, any asked for, and what only this font has (egui drew nothing).
        let wanted = is_emoji_presentation(c) || next == Some(EMOJI_STYLE) || next == Some(KEYCAP) || (!drawn && !c.is_whitespace() && !is_joiner(c));
        if !wanted {
            return None;
        }
        // The whole sequence: style, skin tone, keycap, tags, joined emojis, a flag's pair.
        let mut end = i + 1;
        while let Some(&n) = chars.get(end) {
            if n == EMOJI_STYLE || n == KEYCAP || ('\u{1F3FB}'..='\u{1F3FF}').contains(&n) || ('\u{E0020}'..='\u{E007F}').contains(&n) {
                end += 1;
            } else if n == ZWJ && chars.get(end + 1).is_some() {
                end += 2;
            } else if end == i + 1 && is_regional(c) && is_regional(n) {
                end += 1;
            } else {
                break;
            }
        }
        if end > i + 1 {
            let seq = &chars[i..end];
            let with: Option<Vec<GlyphId>> = seq.iter().map(|c| self.face.glyph_index(*c)).collect();
            let without: Option<Vec<GlyphId>> = seq.iter().filter(|c| **c != EMOJI_STYLE).map(|c| self.face.glyph_index(*c)).collect();
            if let Some(lig) = with.and_then(|g| self.ligature(&g)).or_else(|| without.and_then(|g| self.ligature(&g))) {
                return Some((end - i, lig));
            }
        }
        // No ligature: this one on its own (with its style mark).
        Some((if next == Some(EMOJI_STYLE) { 2 } else { 1 }, glyph))
    }

    /// The font's ligature for these glyphs (flags, skin tones, joined emojis, keycaps).
    fn ligature(&self, glyphs: &[GlyphId]) -> Option<GlyphId> {
        use ttf_parser::gsub::SubstitutionSubtable;
        let (first, rest) = glyphs.split_first()?;
        if rest.is_empty() {
            return None;
        }
        let gsub = self.face.tables().gsub?;
        for lookup in gsub.lookups {
            for subtable in lookup.subtables.into_iter::<SubstitutionSubtable>() {
                let SubstitutionSubtable::Ligature(lig) = subtable else { continue };
                let Some(index) = lig.coverage.get(*first) else { continue };
                let Some(set) = lig.ligature_sets.get(index) else { continue };
                for l in set {
                    if l.components.len() as usize == rest.len() && l.components.into_iter().eq(rest.iter().copied()) {
                        return Some(l.glyph);
                    }
                }
            }
        }
        None
    }

    /// The colour picture for a glyph, made once: (texture, width / height).
    fn picture(&'static self, cache: &mut Cache, textures: &Textures, glyph: GlyphId) -> Option<(egui::TextureId, f32)> {
        let entry = cache.pictures.entry(glyph.0).or_insert_with(|| {
            let image = draw(&self.face, glyph)?;
            let aspect = image.size[0] as f32 / image.size[1].max(1) as f32;
            let options = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
            let id = textures.write().alloc(format!("emoji {}", glyph.0), image.into(), options);
            Some((egui::TextureHandle::new(textures.clone(), id), Vec2::new(aspect, 1.0)))
        });
        entry.as_ref().map(|(t, a)| (t.id(), a.x))
    }
}

const ZWJ: char = '\u{200D}';
const EMOJI_STYLE: char = '\u{FE0F}';
const TEXT_STYLE: char = '\u{FE0E}';
const KEYCAP: char = '\u{20E3}';

fn is_regional(c: char) -> bool {
    ('\u{1F1E6}'..='\u{1F1FF}').contains(&c)
}

fn is_joiner(c: char) -> bool {
    matches!(c, ZWJ | EMOJI_STYLE | TEXT_STYLE | KEYCAP) || ('\u{E0020}'..='\u{E007F}').contains(&c)
}

/// Shown as an emoji (not as a text symbol) without asking (Unicode's Emoji_Presentation).
pub fn is_emoji_presentation(c: char) -> bool {
    const RANGES: &[(u32, u32)] = &[
        (0x231A, 0x231B), (0x23E9, 0x23EC), (0x23F0, 0x23F0), (0x23F3, 0x23F3), (0x25FD, 0x25FE),
        (0x2614, 0x2615), (0x2648, 0x2653), (0x267F, 0x267F), (0x2693, 0x2693), (0x26A1, 0x26A1),
        (0x26AA, 0x26AB), (0x26BD, 0x26BE), (0x26C4, 0x26C5), (0x26CE, 0x26CE), (0x26D4, 0x26D4),
        (0x26EA, 0x26EA), (0x26F2, 0x26F3), (0x26F5, 0x26F5), (0x26FA, 0x26FA), (0x26FD, 0x26FD),
        (0x2705, 0x2705), (0x270A, 0x270B), (0x2728, 0x2728), (0x274C, 0x274C), (0x274E, 0x274E),
        (0x2753, 0x2755), (0x2757, 0x2757), (0x2795, 0x2797), (0x27B0, 0x27B0), (0x27BF, 0x27BF),
        (0x2B1B, 0x2B1C), (0x2B50, 0x2B50), (0x2B55, 0x2B55),
        (0x1F004, 0x1F004), (0x1F0CF, 0x1F0CF), (0x1F18E, 0x1F18E), (0x1F191, 0x1F19A),
        (0x1F1E6, 0x1F1FF), (0x1F201, 0x1F201), (0x1F21A, 0x1F21A), (0x1F22F, 0x1F22F),
        (0x1F232, 0x1F236), (0x1F238, 0x1F23A), (0x1F250, 0x1F251), (0x1F300, 0x1F320),
        (0x1F32D, 0x1F335), (0x1F337, 0x1F37C), (0x1F37E, 0x1F393), (0x1F3A0, 0x1F3CA),
        (0x1F3CF, 0x1F3D3), (0x1F3E0, 0x1F3F0), (0x1F3F4, 0x1F3F4), (0x1F3F8, 0x1F43E),
        (0x1F440, 0x1F440), (0x1F442, 0x1F4FC), (0x1F4FF, 0x1F53D), (0x1F54B, 0x1F54E),
        (0x1F550, 0x1F567), (0x1F57A, 0x1F57A), (0x1F595, 0x1F596), (0x1F5A4, 0x1F5A4),
        (0x1F5FB, 0x1F64F), (0x1F680, 0x1F6C5), (0x1F6CC, 0x1F6CC), (0x1F6D0, 0x1F6D2),
        (0x1F6D5, 0x1F6D7), (0x1F6DC, 0x1F6DF), (0x1F6EB, 0x1F6EC), (0x1F6F4, 0x1F6FC),
        (0x1F7E0, 0x1F7EB), (0x1F7F0, 0x1F7F0), (0x1F90C, 0x1F93A), (0x1F93C, 0x1F945),
        (0x1F947, 0x1F9FF), (0x1FA70, 0x1FAFF),
    ];
    let c = c as u32;
    RANGES.iter().any(|(a, b)| (*a..=*b).contains(&c))
}

// ------------------------------------------------------------------ drawing one emoji

/// One emoji glyph as a colour picture: from the pictures stored in the font, or drawn
/// from its colour layers.
fn draw(face: &'static Face<'static>, glyph: GlyphId) -> Option<egui::ColorImage> {
    if face.is_color_glyph(glyph) {
        return draw_layers(face, glyph);
    }
    let raster = face.glyph_raster_image(glyph, BITMAP_PPEM)?;
    match raster.format {
        ttf_parser::RasterImageFormat::PNG => {
            let image = image::load_from_memory_with_format(raster.data, image::ImageFormat::Png).ok()?.to_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            Some(egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
        }
        ttf_parser::RasterImageFormat::BitmapPremulBgra32 => {
            let size = [raster.width as usize, raster.height as usize];
            let rgba: Vec<u8> = raster.data.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
            (rgba.len() == size[0] * size[1] * 4).then(|| egui::ColorImage::from_rgba_premultiplied(size, &rgba))
        }
        _ => None,
    }
}

/// Draws a COLR (colour layers) glyph: version 0's flat layers, and version 1's gradients,
/// clips, transforms and blending (sweep gradients as their average colour).
fn draw_layers(face: &'static Face<'static>, glyph: GlyphId) -> Option<egui::ColorImage> {
    let size = COLR_SIZE;
    // The em box (advance by ascender to descender), fitted and centred in the square.
    let (asc, desc) = (f32::from(face.ascender()), f32::from(face.descender()));
    let height = (asc - desc).max(1.0);
    let width = f32::from(face.glyph_hor_advance(glyph).unwrap_or(face.units_per_em())).max(1.0);
    let scale = size as f32 / width.max(height);
    let (dx, dy) = ((size as f32 - width * scale) / 2.0, (size as f32 - height * scale) / 2.0);
    let base = tiny_skia::Transform::from_row(scale, 0.0, 0.0, -scale, dx, asc * scale + dy);
    let mut painter = Layers {
        face,
        base,
        size,
        transforms: Vec::new(),
        layers: vec![(tiny_skia::Pixmap::new(size, size)?, tiny_skia::BlendMode::SourceOver)],
        clips: Vec::new(),
        outline: None,
        clipped: false,
    };
    face.paint_color_glyph(glyph, 0, ttf_parser::RgbaColor::new(0, 0, 0, 255), &mut painter)?;
    let (pixmap, _) = painter.layers.into_iter().next()?;
    Some(egui::ColorImage::from_rgba_premultiplied([size as usize, size as usize], pixmap.data()))
}

struct Layers {
    face: &'static Face<'static>,
    base: tiny_skia::Transform,
    size: u32,
    transforms: Vec<tiny_skia::Transform>,
    layers: Vec<(tiny_skia::Pixmap, tiny_skia::BlendMode)>,
    clips: Vec<tiny_skia::Mask>,
    /// The last glyph outlined, in pixels.
    outline: Option<tiny_skia::Path>,
    /// A clip was made from that outline (version 1); without one, a paint fills the
    /// outline itself (version 0).
    clipped: bool,
}

struct Outline(tiny_skia::PathBuilder);

impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quad_to(x1, y1, x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.cubic_to(x1, y1, x2, y2, x, y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

impl Layers {
    fn transform(&self) -> tiny_skia::Transform {
        self.transforms.last().copied().unwrap_or(self.base)
    }

    fn full_mask(&self) -> Option<tiny_skia::Mask> {
        let mut mask = tiny_skia::Mask::new(self.size, self.size)?;
        mask.data_mut().fill(255);
        Some(mask)
    }

    fn clip_to(&mut self, path: Option<tiny_skia::Path>) {
        let mut mask = match self.clips.last() {
            Some(m) => m.clone(),
            None => match self.full_mask() {
                Some(m) => m,
                None => return,
            },
        };
        match path {
            Some(p) => mask.intersect_path(&p, tiny_skia::FillRule::Winding, true, tiny_skia::Transform::identity()),
            None => mask.data_mut().fill(0),
        }
        self.clips.push(mask);
    }

    fn shader(&self, paint: ttf_parser::colr::Paint<'static>) -> Option<tiny_skia::Shader<'static>> {
        use ttf_parser::colr::Paint;
        let t = self.transform();
        let coords = self.face.variation_coordinates();
        let stops = |stops: &mut dyn Iterator<Item = ttf_parser::colr::ColorStop>| {
            let mut stops: Vec<_> = stops.collect();
            stops.sort_by(|a, b| a.stop_offset.total_cmp(&b.stop_offset));
            stops
        };
        let to_stops = |stops: &[ttf_parser::colr::ColorStop]| -> Vec<tiny_skia::GradientStop> { stops.iter().map(|s| tiny_skia::GradientStop::new(s.stop_offset.clamp(0.0, 1.0), color(s.color))).collect() };
        let first = |stops: &[ttf_parser::colr::ColorStop]| stops.first().map(|s| tiny_skia::Shader::SolidColor(color(s.color)));
        match paint {
            Paint::Solid(c) => Some(tiny_skia::Shader::SolidColor(color(c))),
            Paint::LinearGradient(g) => {
                let s = stops(&mut g.stops(0, coords));
                // The colour line runs from p0 towards p1, turned to stand square to p0–p2.
                let (p0, p1, p2) = ((g.x0, g.y0), (g.x1, g.y1), (g.x2, g.y2));
                let d = (p2.0 - p0.0, p2.1 - p0.1);
                let normal = (-d.1, d.0);
                let len = normal.0 * normal.0 + normal.1 * normal.1;
                let end = if len > 0.0 {
                    let k = ((p1.0 - p0.0) * normal.0 + (p1.1 - p0.1) * normal.1) / len;
                    (p0.0 + normal.0 * k, p0.1 + normal.1 * k)
                } else {
                    p1
                };
                tiny_skia::LinearGradient::new(tiny_skia::Point::from_xy(p0.0, p0.1), tiny_skia::Point::from_xy(end.0, end.1), to_stops(&s), spread(g.extend), t).or_else(|| first(&s))
            }
            Paint::RadialGradient(g) => {
                let s = stops(&mut g.stops(0, coords));
                tiny_skia::RadialGradient::new(tiny_skia::Point::from_xy(g.x0, g.y0), tiny_skia::Point::from_xy(g.x1, g.y1), g.r1, to_stops(&s), spread(g.extend), t).or_else(|| first(&s))
            }
            Paint::SweepGradient(g) => {
                let s = stops(&mut g.stops(0, coords));
                if s.is_empty() {
                    return None;
                }
                let n = s.len() as f32;
                let sum = s.iter().fold([0.0f32; 4], |acc, s| [acc[0] + f32::from(s.color.red), acc[1] + f32::from(s.color.green), acc[2] + f32::from(s.color.blue), acc[3] + f32::from(s.color.alpha)]);
                Some(tiny_skia::Shader::SolidColor(tiny_skia::Color::from_rgba8((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, (sum[3] / n) as u8)))
            }
        }
    }
}

fn color(c: ttf_parser::RgbaColor) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.red, c.green, c.blue, c.alpha)
}

fn spread(e: ttf_parser::colr::GradientExtend) -> tiny_skia::SpreadMode {
    match e {
        ttf_parser::colr::GradientExtend::Pad => tiny_skia::SpreadMode::Pad,
        ttf_parser::colr::GradientExtend::Repeat => tiny_skia::SpreadMode::Repeat,
        ttf_parser::colr::GradientExtend::Reflect => tiny_skia::SpreadMode::Reflect,
    }
}

fn blend(mode: ttf_parser::colr::CompositeMode) -> tiny_skia::BlendMode {
    use tiny_skia::BlendMode as B;
    use ttf_parser::colr::CompositeMode as C;
    match mode {
        C::Clear => B::Clear,
        C::Source => B::Source,
        C::Destination => B::Destination,
        C::SourceOver => B::SourceOver,
        C::DestinationOver => B::DestinationOver,
        C::SourceIn => B::SourceIn,
        C::DestinationIn => B::DestinationIn,
        C::SourceOut => B::SourceOut,
        C::DestinationOut => B::DestinationOut,
        C::SourceAtop => B::SourceAtop,
        C::DestinationAtop => B::DestinationAtop,
        C::Xor => B::Xor,
        C::Plus => B::Plus,
        C::Screen => B::Screen,
        C::Overlay => B::Overlay,
        C::Darken => B::Darken,
        C::Lighten => B::Lighten,
        C::ColorDodge => B::ColorDodge,
        C::ColorBurn => B::ColorBurn,
        C::HardLight => B::HardLight,
        C::SoftLight => B::SoftLight,
        C::Difference => B::Difference,
        C::Exclusion => B::Exclusion,
        C::Multiply => B::Multiply,
        C::Hue => B::Hue,
        C::Saturation => B::Saturation,
        C::Color => B::Color,
        C::Luminosity => B::Luminosity,
    }
}

impl ttf_parser::colr::Painter<'static> for Layers {
    fn outline_glyph(&mut self, glyph_id: GlyphId) {
        let mut outline = Outline(tiny_skia::PathBuilder::new());
        self.outline = self.face.outline_glyph(glyph_id, &mut outline).and_then(|_| outline.0.finish()).and_then(|p| p.transform(self.transform()));
        self.clipped = false;
    }

    fn paint(&mut self, paint: ttf_parser::colr::Paint<'static>) {
        let Some(shader) = self.shader(paint) else { return };
        let paint = tiny_skia::Paint { shader, anti_alias: true, ..Default::default() };
        let mask = self.clips.last();
        let Some((pixmap, _)) = self.layers.last_mut() else { return };
        match (&self.outline, self.clipped) {
            // Version 0: the layer's own outline.
            (Some(path), false) => pixmap.fill_path(path, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), mask),
            // Version 1: everything inside the clip.
            _ => {
                if let Some(rect) = tiny_skia::Rect::from_xywh(0.0, 0.0, self.size as f32, self.size as f32) {
                    pixmap.fill_rect(rect, &paint, tiny_skia::Transform::identity(), mask);
                }
            }
        }
    }

    fn push_clip(&mut self) {
        self.clip_to(self.outline.clone());
        self.clipped = true;
    }

    fn push_clip_box(&mut self, clipbox: ttf_parser::colr::ClipBox) {
        let rect = tiny_skia::Rect::from_ltrb(clipbox.x_min, clipbox.y_min, clipbox.x_max, clipbox.y_max);
        let path = rect.map(tiny_skia::PathBuilder::from_rect).and_then(|p| p.transform(self.transform()));
        self.clip_to(path);
        self.clipped = true;
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
    }

    fn push_layer(&mut self, mode: ttf_parser::colr::CompositeMode) {
        if let Some(pixmap) = tiny_skia::Pixmap::new(self.size, self.size) {
            self.layers.push((pixmap, blend(mode)));
        }
    }

    fn pop_layer(&mut self) {
        if self.layers.len() < 2 {
            return;
        }
        let Some((top, mode)) = self.layers.pop() else { return };
        let paint = tiny_skia::PixmapPaint { blend_mode: mode, ..Default::default() };
        if let Some((below, _)) = self.layers.last_mut() {
            below.draw_pixmap(0, 0, top.as_ref(), &paint, tiny_skia::Transform::identity(), None);
        }
    }

    fn push_transform(&mut self, t: ttf_parser::Transform) {
        let next = self.transform().pre_concat(tiny_skia::Transform::from_row(t.a, t.b, t.c, t.d, t.e, t.f));
        self.transforms.push(next);
    }

    fn pop_transform(&mut self) {
        self.transforms.pop();
    }
}

// ------------------------------------------------------------------ invisible marks

/// The characters that only change how the emoji before them looks (emoji or text style,
/// keycap, flag tags): in this font they take no room and draw nothing.
const MARKS: &[(u32, u32)] = &[(0x20E3, 0x20E3), (0xFE0E, 0xFE0F), (0xE0020, 0xE007F)];

/// A tiny font mapping `MARKS` to an empty glyph with no width (it has no outlines and no
/// widths at all): just the tables a font must have, and its character map.
fn marks_font() -> Vec<u8> {
    fn be16(out: &mut Vec<u8>, v: u16) {
        out.extend_from_slice(&v.to_be_bytes());
    }
    fn be32(out: &mut Vec<u8>, v: u32) {
        out.extend_from_slice(&v.to_be_bytes());
    }
    // cmap: one Unicode (full repertoire) subtable, format 13 (many to one): all to glyph 1.
    let mut cmap = Vec::new();
    be16(&mut cmap, 0);
    be16(&mut cmap, 1);
    be16(&mut cmap, 3);
    be16(&mut cmap, 10);
    be32(&mut cmap, 12);
    be16(&mut cmap, 13);
    be16(&mut cmap, 0);
    be32(&mut cmap, 16 + 12 * MARKS.len() as u32);
    be32(&mut cmap, 0);
    be32(&mut cmap, MARKS.len() as u32);
    for (a, b) in MARKS {
        be32(&mut cmap, *a);
        be32(&mut cmap, *b);
        be32(&mut cmap, 1);
    }
    // head: units per em 1000, nothing else of note.
    let mut head = Vec::new();
    be32(&mut head, 0x0001_0000);
    be32(&mut head, 0x0001_0000);
    be32(&mut head, 0);
    be32(&mut head, 0x5F0F_3CF5);
    be16(&mut head, 0);
    be16(&mut head, 1000);
    head.extend_from_slice(&[0; 16]);
    head.extend_from_slice(&[0; 8]);
    be16(&mut head, 0);
    be16(&mut head, 8);
    be16(&mut head, 2);
    be16(&mut head, 0);
    be16(&mut head, 0);
    // hhea: ascender 800, descender -200, no widths.
    let mut hhea = Vec::new();
    be32(&mut hhea, 0x0001_0000);
    be16(&mut hhea, 800);
    be16(&mut hhea, (-200i16) as u16);
    hhea.extend_from_slice(&[0; 14]);
    be16(&mut hhea, 1);
    hhea.extend_from_slice(&[0; 14]);
    be16(&mut hhea, 0);
    // maxp 0.5: two glyphs (.notdef and the empty one).
    let mut maxp = Vec::new();
    be32(&mut maxp, 0x0000_5000);
    be16(&mut maxp, 2);

    let tables: [(&[u8; 4], Vec<u8>); 4] = [(b"cmap", cmap), (b"head", head), (b"hhea", hhea), (b"maxp", maxp)];
    let mut out = Vec::new();
    be32(&mut out, 0x0001_0000);
    be16(&mut out, tables.len() as u16);
    be16(&mut out, 64);
    be16(&mut out, 2);
    be16(&mut out, 0);
    let mut offset = 12 + 16 * tables.len() as u32;
    for (tag, data) in &tables {
        out.extend_from_slice(*tag);
        be32(&mut out, 0);
        be32(&mut out, offset);
        be32(&mut out, data.len() as u32);
        offset += (data.len() as u32).next_multiple_of(4);
    }
    for (_, data) in &tables {
        out.extend_from_slice(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_take_no_room() {
        let data = marks_font();
        let face = Face::parse(&data, 0).expect("a font");
        assert_eq!(face.glyph_index('\u{FE0F}'), Some(GlyphId(1)));
        assert_eq!(face.glyph_index('\u{E0067}'), Some(GlyphId(1)));
        assert_eq!(face.glyph_index('a'), None);
        // And egui lays them out with no width, between ordinary letters.
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("emoji-marks".into(), Arc::new(egui::FontData::from_owned(data)));
        let list = fonts.families.entry(egui::FontFamily::Proportional).or_default();
        list.insert(1, "emoji-marks".into());
        ctx.set_fonts(fonts);
        let _ = ctx.run(Default::default(), |_| {});
        let galley = ctx.fonts(|f| f.layout_no_wrap("a\u{FE0F}\u{20E3}b".into(), egui::FontId::proportional(14.0), Color32::WHITE));
        let glyphs = &galley.rows[0].glyphs;
        assert_eq!(glyphs[1].advance_width, 0.0);
        assert_eq!(glyphs[2].advance_width, 0.0);
        assert!(glyphs[1].uv_rect.is_nothing() && glyphs[2].uv_rect.is_nothing());
        // The line is as tall as without it.
        let plain = egui::Context::default();
        let _ = plain.run(Default::default(), |_| {});
        let before = plain.fonts(|f| f.layout_no_wrap("ab".into(), egui::FontId::proportional(14.0), Color32::WHITE));
        assert_eq!(galley.rows[0].rect.height(), before.rows[0].rect.height());
    }

    #[test]
    fn emoji_by_default_or_not() {
        for c in ['😀', '📍', '👥', '✅', '⭐', '🫠', '🇬'] {
            assert!(is_emoji_presentation(c), "{c}");
        }
        // RustDo's icons stay text.
        for c in ['✖', '☰', '⚙', '✔', '⬆', '🗑', 'a', '#'] {
            assert!(!is_emoji_presentation(c), "{c}");
        }
    }
}


