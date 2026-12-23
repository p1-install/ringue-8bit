use crate::font::{glyph, H, W};
use ringue_core::*;

const OUTLINE: u32 = 0x120e16;
const WHITE: u32 = 0xfff8ea;
const GOLD: u32 = 0xf5b82e;
const GOLD_HI: u32 = 0xffe896;

pub struct Framebuffer {
    pub data: [u8; W * H * 4],
}

impl Framebuffer {
    pub const fn new() -> Self {
        Self {
            data: [0; W * H * 4],
        }
    }

    pub fn clear_transparent(&mut self) {
        self.data.fill(0);
    }

    #[inline]
    pub fn set_px(&mut self, x: i32, y: i32, color: u32, alpha: u8) {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return;
        }
        let idx = (y as usize * W + x as usize) * 4;
        let sr = ((color >> 16) & 0xff) as u32;
        let sg = ((color >> 8) & 0xff) as u32;
        let sb = (color & 0xff) as u32;
        if alpha == 255 {
            self.data[idx] = sr as u8;
            self.data[idx + 1] = sg as u8;
            self.data[idx + 2] = sb as u8;
            self.data[idx + 3] = 255;
        } else {
            let sa = alpha as u32;
            let da = self.data[idx + 3] as u32;
            if da == 0 {
                self.data[idx] = sr as u8;
                self.data[idx + 1] = sg as u8;
                self.data[idx + 2] = sb as u8;
                self.data[idx + 3] = sa as u8;
            } else {
                let inv = 255 - sa;
                let out_a = sa + (da * inv) / 255;
                if out_a > 0 {
                    self.data[idx] =
                        ((sr * sa + self.data[idx] as u32 * da * inv / 255) / out_a) as u8;
                    self.data[idx + 1] =
                        ((sg * sa + self.data[idx + 1] as u32 * da * inv / 255) / out_a) as u8;
                    self.data[idx + 2] =
                        ((sb * sa + self.data[idx + 2] as u32 * da * inv / 255) / out_a) as u8;
                    self.data[idx + 3] = out_a.min(255) as u8;
                }
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.rect_a(x, y, w, h, color, 255);
    }

    pub fn rect_a(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32, alpha: u8) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(W as i32);
        let y1 = (y + h).min(H as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                self.set_px(px, py, color, alpha);
            }
        }
    }

    pub fn rrect_a(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32, alpha: u8) {
        if w <= 2 || h <= 2 {
            self.rect_a(x, y, w, h, color, alpha);
            return;
        }
        self.rect_a(x + 1, y, w - 2, h, color, alpha);
        self.rect_a(x, y + 1, 1, h - 2, color, alpha);
        self.rect_a(x + w - 1, y + 1, 1, h - 2, color, alpha);
    }

    pub fn rrect_out(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32, outline: u32, alpha: u8) {
        self.rrect_a(x - 1, y - 1, w + 2, h + 2, outline, alpha);
        self.rrect_a(x, y, w, h, color, alpha);
    }

    pub fn ellipse_a(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: u32, alpha: u8) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        let rx2 = (rx * rx) as f32;
        let ry2 = (ry * ry) as f32;
        for dy in -ry..=ry {
            let py = cy + dy;
            if py < 0 || py >= H as i32 {
                continue;
            }
            let norm_y = (dy * dy) as f32 / ry2;
            if norm_y > 1.0 {
                continue;
            }
            let span = ((1.0 - norm_y) * rx2).sqrt() as i32;
            let x0 = (cx - span).max(0);
            let x1 = (cx + span + 1).min(W as i32);
            for px in x0..x1 {
                self.set_px(px, py, color, alpha);
            }
        }
    }

    pub fn ellipse_out(
        &mut self,
        cx: i32,
        cy: i32,
        rx: i32,
        ry: i32,
        color: u32,
        outline: u32,
        alpha: u8,
    ) {
        self.ellipse_a(cx, cy, rx + 1, ry + 1, outline, alpha);
        self.ellipse_a(cx, cy, rx, ry, color, alpha);
    }

    pub fn line_a(
        &mut self,
        mut x0: i32,
        mut y0: i32,
        x1: i32,
        y1: i32,
        color: u32,
        thick: i32,
        alpha: u8,
    ) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.rect_a(x0, y0, thick, thick, color, alpha);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    pub fn text(
        &mut self,
        s: &str,
        x: i32,
        y: i32,
        color: u32,
        scale: i32,
        align: u8,
        shadow: Option<u32>,
    ) {
        let count = s.chars().count() as i32;
        let tw = (count * 5 * scale - scale).max(0);
        let sx = match align {
            1 => x - tw / 2,
            2 => x - tw,
            _ => x,
        };
        if let Some(sh) = shadow {
            for ox in [-1, 0, 1] {
                for oy in [-1, 0, 1] {
                    if ox == 0 && oy == 0 {
                        continue;
                    }
                    for (i, ch) in s.chars().enumerate() {
                        let g = glyph(ch);
                        let gx = sx + i as i32 * 5 * scale + ox;
                        for r in 0..5 {
                            for c in 0..4 {
                                if (g[r] & (1 << (3 - c))) != 0 {
                                    self.rect(
                                        gx + c * scale,
                                        y + r as i32 * scale + oy,
                                        scale,
                                        scale,
                                        sh,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        for (i, ch) in s.chars().enumerate() {
            let g = glyph(ch);
            let gx = sx + i as i32 * 5 * scale;
            for r in 0..5 {
                for c in 0..4 {
                    if (g[r] & (1 << (3 - c))) != 0 {
                        self.rect(gx + c * scale, y + r as i32 * scale, scale, scale, color);
                    }
                }
            }
        }
    }
}

/// Visual palette for whoever is standing across from the viewer.
#[derive(Clone, Copy)]
struct OppPalette {
    skin: u32,
    skin_hi: u32,
    skin_dark: u32,
    hair: u32,
    shorts: u32,
    shorts_dark: u32,
    trim: u32,
    gloves: u32,
    glove_hi: u32,
    glove_dark: u32,
    style: BoxerStyle,
}

fn opp_palette(g: &Game, viewer_is_p2: bool) -> OppPalette {
    if viewer_is_p2 {
        // P2 is looking across the ring at P1 (Blue Corner challenger!)
        OppPalette {
            skin: 0xd9996d,
            skin_hi: 0xf4c49c,
            skin_dark: 0x9c5e3a,
            hair: 0x221916,
            shorts: 0x1c56d9,
            shorts_dark: 0x10358f,
            trim: GOLD,
            gloves: 0xe63946,
            glove_hi: 0xff808b,
            glove_dark: 0x8f1a24,
            style: BoxerStyle::Pedrada,
        }
    } else {
        let d = g.profile();
        OppPalette {
            skin: d.skin,
            skin_hi: d.skin_hi,
            skin_dark: d.skin_dark,
            hair: d.hair,
            shorts: d.shorts,
            shorts_dark: d.shorts_dark,
            trim: d.trim,
            gloves: d.gloves,
            glove_hi: d.glove_hi,
            glove_dark: d.glove_dark,
            style: d.style,
        }
    }
}

pub fn render_game(fb: &mut Framebuffer, g: &Game, transparent_bg: bool, viewer_is_p2: bool) {
    if transparent_bg {
        fb.clear_transparent();
    } else {
        draw_fallback_arena(fb, g);
    }

    let mut sx = 0i32;
    let mut sy = 0i32;
    if g.shake_time > 0.0 && g.shake_mag > 0.0 {
        let t = g.global_time * 95.0;
        sx = (t.sin() * g.shake_mag * 1.15).round() as i32;
        sy = ((t * 1.41).cos() * g.shake_mag * 0.95).round() as i32;
    }

    let pulse = 0.04 + (g.global_time * 2.2).sin() * 0.015 + g.crowd_excite * 0.05;
    fb.ellipse_a(160 + sx, 198 + sy, 74, 18, GOLD_HI, (pulse * 255.0) as u8);

    // Perfect Dodge cyan slow-mo tint!
    if g.slowmo_timer > 0.0 {
        fb.rect_a(0, 0, W as i32, H as i32, 0x3ae0ff, 34);
    }

    draw_air_dust(fb, g, sx, sy);

    let (fg, bg) = if viewer_is_p2 { (&g.p2, &g.p1) } else { (&g.p1, &g.p2) };
    let pal = opp_palette(g, viewer_is_p2);

    if g.state == GameState::Title {
        draw_opponent(fb, g, bg, pal, sx, sy + 6, true, viewer_is_p2);
    } else {
        draw_opponent(fb, g, bg, pal, sx, sy, false, viewer_is_p2);
        draw_player(fb, g, fg, sx, sy, viewer_is_p2);
    }

    draw_particles(fb, g, sx, sy);
    draw_floaters(fb, g, sx, sy);

    if g.flash_alpha > 0.0 {
        let a = (g.flash_alpha.clamp(0.0, 1.0) * 185.0) as u8;
        fb.rect_a(0, 0, W as i32, H as i32, g.flash_color, a);
    }
}

fn draw_air_dust(fb: &mut Framebuffer, g: &Game, sx: i32, sy: i32) {
    let tick = g.global_time;
    for i in 0..8 {
        let fi = i as f32;
        let x = (46.0 + ((fi * 43.0 + tick * (7.0 + fi)) % 228.0)) as i32 + sx;
        let y = (34.0 + ((fi * 29.0 + (tick * 0.7 + fi).sin() * 14.0) % 108.0)) as i32 + sy;
        let a = (28.0 + (tick * 3.0 + fi * 1.7).sin().abs() * 55.0) as u8;
        fb.rect_a(x, y, 2, 2, GOLD_HI, a);
    }
}

fn draw_fallback_arena(fb: &mut Framebuffer, g: &Game) {
    let (top, mid, mat) = match g.profile().style {
        BoxerStyle::Raio => (0x0c081c, 0x181134, 0x2d2466),
        BoxerStyle::Martelo => (0x170a0e, 0x261016, 0x56202a),
        BoxerStyle::Pedrada => (0x120f12, 0x1d181e, 0x3b3530),
    };
    fb.rect(0, 0, W as i32, 90, top);
    fb.rect(0, 90, W as i32, 84, mid);
    fb.rect(0, 174, W as i32, 66, mat);
    fb.rect(0, 174, W as i32, 2, 0xd8d0c0);
    fb.rect(0, 138, W as i32, 3, 0xe63946);
    fb.rect(0, 152, W as i32, 3, 0xf2ece0);
    fb.rect(0, 166, W as i32, 3, 0x2b7fff);
}

fn draw_boxing_glove(
    fb: &mut Framebuffer,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    base: u32,
    hi: u32,
    dark: u32,
    outline: u32,
    wrist_dir: i32,
    alpha: u8,
) {
    let cuff_y = if wrist_dir >= 0 {
        cy + ry - 2
    } else {
        cy - ry - 4
    };
    fb.rrect_out(cx - (rx - 2), cuff_y, (rx - 2) * 2, 6, 0xf0eadb, outline, alpha);
    fb.rect_a(cx - (rx - 2), cuff_y + 4, (rx - 2) * 2, 2, 0xc0b7a4, alpha);
    fb.ellipse_out(cx, cy, rx, ry, base, outline, alpha);
    fb.ellipse_a(
        cx + 1,
        cy + (ry / 3),
        (rx - 2).max(2),
        (ry / 2).max(2),
        dark,
        alpha,
    );
    fb.ellipse_a(
        cx - 1,
        cy - 1,
        (rx - 2).max(2),
        (ry - 2).max(2),
        base,
        alpha,
    );
    let tx = if cx < 160 {
        cx + rx - 3
    } else {
        cx - rx + 3
    };
    fb.ellipse_out(tx, cy + 2, (rx / 3).max(2), (ry / 2).max(2), dark, outline, alpha);
    fb.ellipse_a(
        cx - (rx / 3),
        cy - (ry / 3),
        (rx / 2).max(2),
        (ry / 3).max(2),
        hi,
        alpha,
    );
    fb.rect_a(cx - (rx / 3), cy - (ry / 2), (rx / 3).max(2), 2, WHITE, alpha);
}

fn draw_dizzy_stars(fb: &mut Framebuffer, cx: i32, cy: i32, count: usize, t: f32) {
    for i in 0..count {
        let ang = t * 6.5 + (i as f32 * core::f32::consts::TAU) / count as f32;
        let sx = cx + (ang.cos() * 20.0) as i32;
        let sy = cy + (ang.sin() * 6.0) as i32;
        fb.rrect_out(sx - 3, sy - 1, 7, 3, GOLD_HI, OUTLINE, 255);
        fb.rrect_out(
            sx - 1,
            sy - 3,
            3,
            7,
            if i % 2 == 0 { GOLD } else { WHITE },
            OUTLINE,
            255,
        );
    }
}

fn draw_opponent_body(
    fb: &mut Framebuffer,
    g: &Game,
    p: &Fighter,
    d: OppPalette,
    ox: i32,
    oy: i32,
    alpha: u8,
    title_mode: bool,
    viewer_is_p2: bool,
) {
    let is_hit = p.hit_flash > 0.0 && alpha == 255;

    // Fiery aura ring when opponent enters low-HP FURY mode!
    if p.fury && alpha == 255 {
        let pulse = ((g.global_time * 12.0).sin() * 5.0).round() as i32;
        fb.ellipse_a(ox, oy - 34, 46 + pulse, 56 + pulse, 0xff4518, 42);
        fb.ellipse_a(ox, oy - 34, 38 + pulse / 2, 46 + pulse / 2, 0xffa030, 32);
    }

    let skin = if is_hit { 0xfff1d4 } else { d.skin };
    let skin_hi = if is_hit { WHITE } else { d.skin_hi };
    let skin_d = if is_hit { 0xf5c882 } else { d.skin_dark };
    let shorts = if is_hit { WHITE } else { d.shorts };
    let shorts_d = if is_hit { 0xe8e0d0 } else { d.shorts_dark };
    let gloves = if is_hit { 0xfff4bf } else { d.gloves };
    let glove_hi = if is_hit { WHITE } else { d.glove_hi };
    let glove_d = if is_hit { GOLD } else { d.glove_dark };

    let (sh_w, waist_w, torso_h) = match d.style {
        BoxerStyle::Martelo => (36, 25, 42),
        BoxerStyle::Raio => (28, 19, 38),
        BoxerStyle::Pedrada => (32, 22, 40),
    };

    let step = if p.action == FighterAction::Idle {
        ((g.global_time * 5.2).sin() * 2.5).round() as i32
    } else {
        0
    };

    // --- Legs & Boots ---
    let lx = ox - 15 - step.abs() / 2;
    let rx = ox + 15 + step.abs() / 2;
    fb.rrect_out(lx - 7, oy + 4, 15, 22, skin, OUTLINE, alpha);
    fb.rect_a(lx - 7, oy + 4, 4, 21, skin_d, alpha);
    fb.rect_a(lx + 4, oy + 5, 3, 18, skin_hi, alpha);
    fb.rrect_out(rx - 8, oy + 4, 15, 22, skin, OUTLINE, alpha);
    fb.rect_a(rx + 3, oy + 4, 4, 21, skin_d, alpha);
    fb.rect_a(rx - 7, oy + 5, 3, 18, skin_hi, alpha);
    fb.rrect_out(lx - 10, oy + 24, 19, 13, 0x20222d, OUTLINE, alpha);
    fb.rect_a(lx - 10, oy + 24, 19, 4, d.trim, alpha);
    fb.rect_a(lx - 4, oy + 28, 5, 6, 0xeee6d8, alpha);
    fb.rect_a(lx - 10, oy + 34, 19, 3, 0x0e0c12, alpha);
    fb.rrect_out(rx - 9, oy + 24, 19, 13, 0x20222d, OUTLINE, alpha);
    fb.rect_a(rx - 9, oy + 24, 19, 4, d.trim, alpha);
    fb.rect_a(rx - 1, oy + 28, 5, 6, 0xeee6d8, alpha);
    fb.rect_a(rx - 9, oy + 34, 19, 3, 0x0e0c12, alpha);

    // --- Trunks ---
    fb.rrect_out(ox - waist_w - 3, oy - 13, (waist_w + 3) * 2, 24, shorts, OUTLINE, alpha);
    fb.rect_a(ox - waist_w - 3, oy - 9, 5, 19, shorts_d, alpha);
    fb.rect_a(ox + waist_w - 2, oy - 9, 5, 19, shorts_d, alpha);
    fb.rect_a(ox - waist_w, oy - 8, 3, 18, d.trim, alpha);
    fb.rect_a(ox + waist_w - 3, oy - 8, 3, 18, d.trim, alpha);
    fb.rect_a(ox - 2, oy + 2, 4, 9, shorts_d, alpha);
    fb.rrect_out(
        ox - waist_w - 2,
        oy - 18,
        (waist_w + 2) * 2,
        8,
        if d.style == BoxerStyle::Martelo { GOLD } else { d.trim },
        OUTLINE,
        alpha,
    );
    fb.rrect_out(
        ox - 8,
        oy - 19,
        16,
        10,
        if d.style == BoxerStyle::Martelo { GOLD_HI } else { WHITE },
        OUTLINE,
        alpha,
    );
    if d.style == BoxerStyle::Martelo {
        fb.rect_a(ox - 4, oy - 16, 8, 4, 0xc82a38, alpha);
    }

    // --- Torso ---
    let torso_top = oy - 16 - torso_h;
    fb.rrect_out(ox - waist_w + 1, torso_top + 18, (waist_w - 1) * 2, torso_h - 14, skin, OUTLINE, alpha);
    fb.rrect_out(ox - sh_w, torso_top + 2, sh_w * 2, 26, skin, OUTLINE, alpha);
    fb.ellipse_out(ox - sh_w + 4, torso_top + 11, 11, 10, skin, OUTLINE, alpha);
    fb.ellipse_out(ox + sh_w - 4, torso_top + 11, 11, 10, skin, OUTLINE, alpha);
    fb.rrect_a(ox - sh_w + 4, torso_top + 3, (sh_w - 4) * 2, 24, skin, alpha);
    fb.rrect_a(ox - waist_w + 2, torso_top + 18, (waist_w - 2) * 2, torso_h - 15, skin, alpha);
    fb.rect_a(ox - sh_w + 2, torso_top + 3, 18, 4, skin_hi, alpha);
    fb.rect_a(ox + sh_w - 20, torso_top + 3, 18, 4, skin_hi, alpha);
    fb.rrect_a(ox - sh_w + 10, torso_top + 12, sh_w - 12, 9, skin_hi, alpha);
    fb.rrect_a(ox + 2, torso_top + 12, sh_w - 12, 9, skin_hi, alpha);
    fb.rect_a(ox - sh_w + 9, torso_top + 20, sh_w - 11, 2, skin_d, alpha);
    fb.rect_a(ox + 2, torso_top + 20, sh_w - 11, 2, skin_d, alpha);
    fb.rect_a(ox - 1, torso_top + 11, 2, 26, skin_d, alpha);
    fb.rect_a(ox - 8, torso_top + 26, 16, 1, skin_d, alpha);
    fb.rect_a(ox - 7, torso_top + 31, 14, 1, skin_d, alpha);
    fb.rect_a(ox - sh_w + 2, torso_top + 15, 4, 12, skin_d, alpha);
    fb.rect_a(ox + sh_w - 6, torso_top + 15, 4, 12, skin_d, alpha);
    fb.rect_a(ox - waist_w + 2, torso_top + 24, 3, 13, skin_d, alpha);
    fb.rect_a(ox + waist_w - 5, torso_top + 24, 3, 13, skin_d, alpha);

    // --- Head ---
    let hx = ox + if is_hit { p.hit_side as i32 * 5 } else { 0 };
    let hy = torso_top - 16 + if is_hit { -2 } else { 0 };
    fb.rrect_out(ox - 8, torso_top - 5, 16, 10, skin_d, OUTLINE, alpha);
    fb.rect_a(ox - 5, torso_top - 2, 10, 5, skin, alpha);
    fb.ellipse_out(hx - 16, hy + 1, 4, 6, skin_d, OUTLINE, alpha);
    fb.ellipse_out(hx + 16, hy + 1, 4, 6, skin_d, OUTLINE, alpha);
    fb.ellipse_out(hx, hy - 1, 15, 17, skin, OUTLINE, alpha);
    fb.rrect_a(hx - 13, hy + 2, 26, 12, skin, alpha);
    fb.rrect_a(hx - 10, hy + 10, 20, 6, skin_d, alpha);
    fb.ellipse_a(hx - 4, hy - 8, 8, 5, skin_hi, alpha);

    match d.style {
        BoxerStyle::Pedrada => {
            fb.rrect_out(hx - 15, hy - 20, 30, 10, d.hair, OUTLINE, alpha);
            fb.rrect_out(hx - 11, hy - 24, 20, 6, d.hair, OUTLINE, alpha);
            fb.rect_a(hx - 9, hy - 22, 12, 2, 0x4b3328, alpha);
            if !viewer_is_p2 {
                fb.rect_a(hx - 10, hy + 10, 20, 4, skin_d, alpha);
            }
        }
        BoxerStyle::Raio => {
            fb.ellipse_out(hx, hy - 14, 16, 8, d.hair, OUTLINE, alpha);
            let tail = ((g.global_time * 10.0).sin() * 4.0) as i32;
            fb.ellipse_out(hx + 17, hy - 12 + tail / 2, 7, 10, d.hair, OUTLINE, alpha);
            fb.rrect_out(hx - 16, hy - 12, 32, 4, d.trim, OUTLINE, alpha);
            fb.rect_a(hx - 14, hy - 11, 22, 1, 0xbcf7ff, alpha);
            fb.rrect_out(hx + 15, hy - 11 + tail, 10, 3, d.trim, OUTLINE, alpha);
            fb.rrect_out(hx + 21, hy - 8 + tail, 8, 3, d.trim, OUTLINE, alpha);
        }
        BoxerStyle::Martelo => {
            fb.rrect_out(hx - 15, hy - 19, 30, 8, d.hair, OUTLINE, alpha);
            fb.rect_a(hx - 11, hy - 18, 16, 2, 0x3b3030, alpha);
            fb.rrect_out(hx - 14, hy + 5, 28, 10, d.hair, OUTLINE, alpha);
            fb.rect_a(hx - 9, hy + 6, 18, 3, skin, alpha);
            fb.rect_a(hx - 5, hy + 12, 10, 2, 0x382a2a, alpha);
        }
    }

    // --- Facial Expressions ---
    let nose_y = hy + 2;
    if p.action == FighterAction::Stun || is_hit || p.action == FighterAction::Hit {
        fb.line_a(hx - 9, hy - 4, hx - 5, hy, OUTLINE, 2, alpha);
        fb.line_a(hx - 5, hy - 4, hx - 9, hy, OUTLINE, 2, alpha);
        fb.line_a(hx + 5, hy - 4, hx + 9, hy, OUTLINE, 2, alpha);
        fb.line_a(hx + 9, hy - 4, hx + 5, hy, OUTLINE, 2, alpha);
        fb.rrect_out(hx - 6, hy + 6, 12, 5, 0x451218, OUTLINE, alpha);
        fb.rect_a(hx - 4, hy + 7, 8, 2, WHITE, alpha);
    } else if (p.action == FighterAction::Telegraph && !p.feinting) || p.fury {
        fb.rect_a(hx - 9, hy - 3, 6, 4, WHITE, alpha);
        fb.rect_a(hx + 3, hy - 3, 6, 4, WHITE, alpha);
        fb.rect_a(hx - 7, hy - 2, 3, 3, if p.fury { 0xff5a1f } else { 0xff2b40 }, alpha);
        fb.rect_a(hx + 4, hy - 2, 3, 3, if p.fury { 0xff5a1f } else { 0xff2b40 }, alpha);
        fb.line_a(hx - 10, hy - 6, hx - 3, hy - 3, d.hair, 2, alpha);
        fb.line_a(hx + 10, hy - 6, hx + 3, hy - 3, d.hair, 2, alpha);
        fb.rrect_a(hx - 6, hy + 6, 12, 5, 0x3b1218, alpha);
        fb.rect_a(hx - 4, hy + 7, 8, 2, WHITE, alpha);
    } else {
        fb.rect_a(hx - 9, hy - 3, 6, 3, WHITE, alpha);
        fb.rect_a(hx + 3, hy - 3, 6, 3, WHITE, alpha);
        fb.rect_a(hx - 7, hy - 3, 3, 3, OUTLINE, alpha);
        fb.rect_a(hx + 5, hy - 3, 3, 3, OUTLINE, alpha);
        fb.rect_a(hx - 10, hy - 5, 8, 2, d.hair, alpha);
        fb.rect_a(hx + 2, hy - 5, 8, 2, d.hair, alpha);
        fb.rect_a(hx - 2, nose_y, 4, 2, skin_d, alpha);
        fb.rect_a(hx - 5, hy + 7, 10, 2, 0x4b1d20, alpha);
        fb.rect_a(hx - 3, hy + 7, 7, 1, WHITE, alpha);
        if title_mode {
            fb.rect_a(hx + 4, hy + 6, 2, 1, 0x4b1d20, alpha);
        }
    }

    // --- Arms & Gloves (with High/Low Guard + Body punches + Telegraphs!) ---
    let mut lgx = ox - sh_w - 2;
    let mut lgy = torso_top + 26;
    let mut lrx = 11i32;
    let mut lry = 11i32;
    let mut rgx = ox + sh_w + 2;
    let mut rgy = torso_top + 26;
    let mut rrx = 11i32;
    let mut rry = 11i32;

    let guard_high = (p.guard_zone == GuardZone::High && p.action == FighterAction::Idle)
        || p.action == FighterAction::Block;
    let guard_low = p.guard_zone == GuardZone::Low && p.action == FighterAction::Idle;

    if guard_high {
        lgx = ox - 14;
        lgy = hy + 6;
        rgx = ox + 14;
        rgy = hy + 6;
    } else if guard_low {
        lgx = ox - 14;
        lgy = torso_top + 28;
        rgx = ox + 14;
        rgy = torso_top + 28;
    } else if p.action == FighterAction::Stun || p.action == FighterAction::Recover {
        lgx = ox - sh_w - 14;
        lgy = oy - 4;
        rgx = ox + sh_w + 14;
        rgy = oy - 4;
    } else if p.action == FighterAction::Telegraph {
        let t = 1.0 - p.timer / p.duration.max(0.01);
        let ease = t * t;
        match p.attack_type {
            AttackType::JabL => {
                lgx = ox - sh_w - 12;
                lgy = torso_top + 8 - (ease * 18.0) as i32;
                lrx = 13;
                lry = 13;
            }
            AttackType::JabR => {
                rgx = ox + sh_w + 12;
                rgy = torso_top + 8 - (ease * 18.0) as i32;
                rrx = 13;
                rry = 13;
            }
            AttackType::BodyL => {
                lgx = ox - sh_w - 16;
                lgy = torso_top + 32 + (ease * 8.0) as i32;
                lrx = 13;
                lry = 13;
            }
            AttackType::BodyR => {
                rgx = ox + sh_w + 16;
                rgy = torso_top + 32 + (ease * 8.0) as i32;
                rrx = 13;
                rry = 13;
            }
            AttackType::HookL => {
                rgx = ox + sh_w + 18 + (ease * 14.0) as i32;
                rgy = torso_top + 12 - (ease * 10.0) as i32;
                rrx = 13;
                rry = 13;
            }
            AttackType::HookR => {
                lgx = ox - sh_w - 18 - (ease * 14.0) as i32;
                lgy = torso_top + 12 - (ease * 10.0) as i32;
                lrx = 13;
                lry = 13;
            }
            AttackType::Upper => {
                rgx = ox + sh_w + 8;
                rgy = oy + 8 + (ease * 10.0) as i32;
                lgy = torso_top + 4;
                rrx = 14;
                rry = 14;
            }
        }
    } else if matches!(
        p.action,
        FighterAction::Attack
            | FighterAction::PunchL
            | FighterAction::PunchR
            | FighterAction::BodyL
            | FighterAction::BodyR
            | FighterAction::Special
    ) {
        // Mirror left/right properly when a human opponent faces the viewer in PvP!
        let is_pvp_human = g.mode != MODE_ARCADE && p.action != FighterAction::Attack;
        let is_left_hand = matches!(p.action, FighterAction::PunchL | FighterAction::BodyL)
            || (p.action == FighterAction::Attack
                && matches!(p.attack_type, AttackType::JabL | AttackType::HookR | AttackType::BodyL));
        let screen_left = if viewer_is_p2 || (g.mode != MODE_ARCADE) {
            // Opposing fighter's LEFT hand crosses to viewer's RIGHT side!
            !is_left_hand
        } else {
            is_left_hand
        };
        let is_low = matches!(p.action, FighterAction::BodyL | FighterAction::BodyR)
            || p.attack_type.is_low();
        let is_spec = p.action == FighterAction::Special;

        if is_pvp_human && !p.hit_applied {
            // Clear readable PvP windup: glove pulls back before impact + directional chevron!
            if is_spec {
                rgx = ox + sh_w + 10;
                rgy = oy + 10;
                lgy = torso_top + 6;
                rrx = 14;
                rry = 14;
            } else if screen_left {
                lgx = ox - sh_w - 16;
                lgy = if is_low { torso_top + 34 } else { torso_top + 2 };
                lrx = 13;
                lry = 13;
            } else {
                rgx = ox + sh_w + 16;
                rgy = if is_low { torso_top + 34 } else { torso_top + 2 };
                rrx = 13;
                rry = 13;
            }
        } else {
            let target_y = if is_low { oy + 24 } else { oy + 10 };
            if screen_left {
                lgx = ox - 12;
                lgy = target_y;
                lrx = 19;
                lry = 19;
                fb.ellipse_a(ox - 18, target_y - 16, 14, 24, glove_hi, 110);
            } else {
                rgx = ox + 12;
                rgy = target_y;
                rrx = 19;
                rry = 19;
                fb.ellipse_a(ox + 18, target_y - 16, 14, 24, glove_hi, 110);
            }
        }
    } else {
        let gb = ((g.global_time * 5.8 + 0.8).sin() * 4.0).round() as i32;
        lgy = torso_top + 20 + gb;
        rgy = torso_top + 20 - gb;
    }

    let lelx = (ox - sh_w - 2 + lgx) / 2;
    let lely = torso_top + 28;
    let relx = (ox + sh_w + 2 + rgx) / 2;
    let rely = torso_top + 28;
    fb.line_a(ox - sh_w + 2, torso_top + 12, lelx, lely, OUTLINE, 12, alpha);
    fb.line_a(lelx, lely, lgx, lgy + 4, OUTLINE, 11, alpha);
    fb.line_a(ox - sh_w + 2, torso_top + 12, lelx, lely, skin, 10, alpha);
    fb.line_a(lelx, lely, lgx, lgy + 4, skin, 9, alpha);

    fb.line_a(ox + sh_w - 2, torso_top + 12, relx, rely, OUTLINE, 12, alpha);
    fb.line_a(relx, rely, rgx, rgy + 4, OUTLINE, 11, alpha);
    fb.line_a(ox + sh_w - 2, torso_top + 12, relx, rely, skin, 10, alpha);
    fb.line_a(relx, rely, rgx, rgy + 4, skin, 9, alpha);

    draw_boxing_glove(fb, lgx, lgy, lrx, lry, gloves, glove_hi, glove_d, OUTLINE, 1, alpha);
    draw_boxing_glove(fb, rgx, rgy, rrx, rry, gloves, glove_hi, glove_d, OUTLINE, 1, alpha);

    // Clear diegetic HIGH vs LOW guard shield!
    if alpha == 255 {
        if guard_high {
            fb.rrect_a(ox - 24, hy - 6, 48, 3, 0x76c7ff, 190);
            fb.rrect_a(ox - 20, hy + 16, 40, 2, 0x76c7ff, 110);
        } else if guard_low {
            fb.rrect_a(ox - 24, torso_top + 18, 48, 3, 0xffc857, 190);
            fb.rrect_a(ox - 22, torso_top + 38, 44, 3, 0xffc857, 170);
        }
    }

    // Diegetic Telegraph: faint white pulse on FEINT, bold gold/red ! + directional arrow on REAL strike!
    if p.action == FighterAction::Telegraph && alpha == 255 {
        let on_right = matches!(
            p.attack_type,
            AttackType::JabR | AttackType::HookL | AttackType::BodyR | AttackType::Upper
        );
        let fx = ox + if on_right { sh_w + 26 } else { -sh_w - 26 };
        let fy = if p.attack_type == AttackType::Upper {
            oy - 12
        } else if p.attack_type.is_low() {
            torso_top + 30
        } else {
            hy - 4
        };
        if p.feinting {
            // Subtle pale shimmer — no !, teaches the player to wait for the real flash!
            fb.ellipse_a(fx, fy, 7, 7, WHITE, 140);
        } else {
            let blink = ((g.global_time * 26.0) as i32) % 2 == 0;
            let star_col = if p.attack_type == AttackType::Upper {
                if blink { 0xffb36b } else { 0xff4526 }
            } else if p.attack_type.is_low() {
                if blink { 0xffe896 } else { 0xff9f1c }
            } else if blink {
                GOLD_HI
            } else {
                GOLD
            };
            fb.ellipse_out(fx, fy, 11, 11, star_col, OUTLINE, 255);
            fb.rect(fx - 15, fy - 2, 30, 4, star_col);
            fb.rect(fx - 2, fy - 15, 4, 30, star_col);
            fb.text("!", fx + 1, fy - 4, 0xb01e00, 2, 1, None);

            // Explicit directional dodge chevron right below the flash!
            let safe = p.attack_type.safe_dodge_dir();
            if safe < 0 {
                fb.text("<", fx, fy + 16, 0x6ff0ff, 2, 1, Some(OUTLINE));
            } else if safe > 0 {
                fb.text(">", fx, fy + 16, 0x6ff0ff, 2, 1, Some(OUTLINE));
            }
        }
    }

    // Readable PvP telegraph indicator during human punch windup!
    let pvp_windup = g.mode != MODE_ARCADE
        && alpha == 255
        && !p.hit_applied
        && matches!(
            p.action,
            FighterAction::PunchL
                | FighterAction::PunchR
                | FighterAction::BodyL
                | FighterAction::BodyR
                | FighterAction::Special
        );
    if pvp_windup {
        let is_left_hand = matches!(p.action, FighterAction::PunchL | FighterAction::BodyL);
        let is_low = matches!(p.action, FighterAction::BodyL | FighterAction::BodyR);
        let is_spec = p.action == FighterAction::Special;
        // Opponent's LEFT crosses to viewer's RIGHT -> flash appears on RIGHT, dodge LEFT (<)!
        let on_right = is_left_hand || is_spec;
        let fx = ox + if on_right { sh_w + 24 } else { -sh_w - 24 };
        let fy = if is_spec {
            oy - 10
        } else if is_low {
            torso_top + 30
        } else {
            hy - 4
        };
        let col = if is_spec {
            0xff5a2a
        } else if is_low {
            0xffb703
        } else {
            GOLD_HI
        };
        fb.ellipse_out(fx, fy, 9, 9, col, OUTLINE, 255);
        fb.text("!", fx + 1, fy - 4, 0xb01e00, 2, 1, None);
        if !is_spec {
            fb.text(if is_left_hand { "<" } else { ">" }, fx, fy + 14, 0x6ff0ff, 2, 1, Some(OUTLINE));
        }
    }

    if (p.action == FighterAction::Stun || p.action == FighterAction::Recover || p.guard_break)
        && alpha == 255
    {
        draw_dizzy_stars(fb, hx, hy - 26, 3, g.global_time);
    }
}

fn draw_opponent(
    fb: &mut Framebuffer,
    g: &Game,
    p: &Fighter,
    pal: OppPalette,
    sx: i32,
    sy: i32,
    title_mode: bool,
    viewer_is_p2: bool,
) {
    let base_y = 158 + sy;
    let bob = if p.action == FighterAction::Idle {
        ((g.global_time * 5.2).sin() * 2.5).abs().round() as i32
    } else {
        0
    };
    let mut ox = 160 + sx;
    let mut oy = base_y + bob;

    if p.hit_jiggle > 0.0 {
        let j = (g.global_time * 120.0).sin() * p.hit_jiggle * 7.0;
        ox += j.round() as i32;
    }

    fb.ellipse_a(160 + sx, 198 + sy, 38, 9, OUTLINE, 125);

    if p.action == FighterAction::Down {
        let fall = (p.timer * 4.0).clamp(0.0, 1.0);
        let dy = 176 + (fall * 18.0) as i32 + sy;
        fb.ellipse_a(160 + sx, dy + 14, 52, 11, OUTLINE, 130);
        fb.rrect_out(118 + sx, dy, 28, 12, pal.skin_dark, OUTLINE, 255);
        fb.rrect_out(142 + sx, dy - 2, 24, 15, pal.shorts, OUTLINE, 255);
        fb.rrect_out(162 + sx, dy - 3, 28, 16, pal.skin, OUTLINE, 255);
        fb.ellipse_out(196 + sx, dy + 2, 12, 10, pal.skin, OUTLINE, 255);
        fb.rrect_out(194 + sx, dy - 8, 14, 7, pal.hair, OUTLINE, 255);
        draw_dizzy_stars(fb, 200 + sx, dy - 16, 3, g.global_time);
        return;
    }

    let mut ghost_ox = None;
    match p.action {
        FighterAction::Hit => {
            ox += p.hit_side as i32 * 10;
            oy -= 4;
        }
        FighterAction::DodgeL => {
            let curve = (p.timer / p.duration.max(0.01) * core::f32::consts::PI).sin();
            // Mirror horizontal dodge direction when opponent faces the viewer!
            let dir = if g.mode != MODE_ARCADE || viewer_is_p2 {
                1.0
            } else {
                -1.0
            };
            ox += (curve * 42.0 * dir) as i32;
            ghost_ox = Some(ox - (16.0 * dir) as i32);
        }
        FighterAction::DodgeR => {
            let curve = (p.timer / p.duration.max(0.01) * core::f32::consts::PI).sin();
            let dir = if g.mode != MODE_ARCADE || viewer_is_p2 {
                -1.0
            } else {
                1.0
            };
            ox += (curve * 42.0 * dir) as i32;
            ghost_ox = Some(ox - (16.0 * dir) as i32);
        }
        FighterAction::Telegraph => {
            let t = 1.0 - p.timer / p.duration.max(0.01);
            match p.attack_type {
                AttackType::HookL => ox += (t * 16.0) as i32,
                AttackType::HookR => ox -= (t * 16.0) as i32,
                AttackType::Upper => oy += (t * 12.0) as i32,
                AttackType::BodyL | AttackType::BodyR => oy += (t * 7.0) as i32,
                _ => oy -= (t * 5.0) as i32,
            }
        }
        FighterAction::Attack
        | FighterAction::PunchL
        | FighterAction::PunchR
        | FighterAction::BodyL
        | FighterAction::BodyR
        | FighterAction::Special => {
            oy += 10;
        }
        FighterAction::Stun | FighterAction::Recover => {
            ox += ((g.global_time * 16.0).sin() * 4.5) as i32;
            oy += 4;
        }
        _ => {}
    }

    if let Some(gox) = ghost_ox {
        draw_opponent_body(fb, g, p, pal, gox, oy, 75, title_mode, viewer_is_p2);
    }
    draw_opponent_body(fb, g, p, pal, ox, oy, 255, title_mode, viewer_is_p2);
}

fn draw_player_body(
    fb: &mut Framebuffer,
    g: &Game,
    p: &Fighter,
    px: i32,
    py: i32,
    alpha: u8,
    viewer_is_p2: bool,
) {
    let exhausted = p.exhaust_timer > 0.0;
    let hurt = p.action == FighterAction::Hurt && alpha == 255;

    let skin = if hurt {
        0xffa0ad
    } else if exhausted {
        0x8b96d6
    } else {
        0xd9996d
    };
    let skin_hi = if exhausted { 0xb5bff0 } else { 0xf4c49c };
    let skin_d = if exhausted { 0x5c67a3 } else { 0x9c5e3a };

    // P1 wears BLUE corner trunks; P2 wears RED corner trunks so corner identity is unmistakable!
    let (trunks, trunks_d) = if viewer_is_p2 {
        (0xc82636, 0x7c1420)
    } else {
        (0x1c56d9, 0x10358f)
    };
    let (glv, glv_hi, glv_d) = if viewer_is_p2 {
        (0x2f80ff, 0x8bc2ff, 0x15479c)
    } else {
        (0xe63946, 0xff808b, 0x8f1a24)
    };

    fb.rrect_out(px - 26, py + 12, 52, 34, trunks, OUTLINE, alpha);
    fb.rect_a(px - 26, py + 16, 7, 29, trunks_d, alpha);
    fb.rect_a(px + 19, py + 16, 7, 29, trunks_d, alpha);
    fb.rect_a(px - 17, py + 16, 4, 29, GOLD, alpha);
    fb.rect_a(px + 13, py + 16, 4, 29, GOLD, alpha);
    fb.rect_a(px - 2, py + 24, 4, 21, trunks_d, alpha);
    fb.rrect_out(px - 26, py + 8, 52, 8, GOLD, OUTLINE, alpha);
    fb.rect_a(px - 24, py + 9, 48, 2, GOLD_HI, alpha);

    fb.rrect_out(px - 25, py - 14, 50, 26, skin, OUTLINE, alpha);
    fb.rrect_out(px - 31, py - 24, 62, 22, skin, OUTLINE, alpha);
    fb.ellipse_out(px - 28, py - 14, 10, 10, skin, OUTLINE, alpha);
    fb.ellipse_out(px + 28, py - 14, 10, 10, skin, OUTLINE, alpha);
    fb.rrect_a(px - 29, py - 23, 58, 22, skin, alpha);
    fb.rrect_a(px - 24, py - 12, 48, 23, skin, alpha);
    fb.rect_a(px - 29, py - 22, 58, 3, skin_hi, alpha);
    fb.rect_a(px - 2, py - 20, 4, 28, skin_d, alpha);
    fb.rrect_a(px - 19, py - 16, 12, 11, skin_hi, alpha);
    fb.rrect_a(px + 7, py - 16, 12, 11, skin_hi, alpha);
    fb.rect_a(px - 20, py - 4, 12, 2, skin_d, alpha);
    fb.rect_a(px + 8, py - 4, 12, 2, skin_d, alpha);

    fb.rrect_out(px - 10, py - 30, 20, 10, skin_d, OUTLINE, alpha);
    fb.ellipse_out(px - 14, py - 38, 3, 5, skin_d, OUTLINE, alpha);
    fb.ellipse_out(px + 14, py - 38, 3, 5, skin_d, OUTLINE, alpha);
    fb.ellipse_out(px, py - 40, 14, 15, 0x221916, OUTLINE, alpha);
    fb.rrect_a(px - 11, py - 33, 22, 8, skin_d, alpha);
    fb.rect_a(px - 9, py - 50, 14, 3, 0x45322c, alpha);

    if exhausted && alpha == 255 && ((g.global_time * 9.0) as i32) % 2 == 0 {
        fb.rect(px - 19, py - 36, 3, 6, 0x4de2ff);
        fb.rect(px + 17, py - 32, 3, 6, 0x4de2ff);
    }

    let mut lgx = px - 42;
    let mut lgy = py - 24;
    let mut lrx = 14i32;
    let mut lry = 14i32;
    let mut rgx = px + 42;
    let mut rgy = py - 24;
    let mut rrx = 14i32;
    let mut rry = 14i32;
    let mut spec_glove = false;

    match p.action {
        FighterAction::Block => {
            lgx = px - 18;
            lgy = py - 42;
            rgx = px + 18;
            rgy = py - 42;
            fb.rrect_a(px - 26, py - 54, 52, 2, 0x8be4ff, 140);
        }
        FighterAction::PunchL => {
            let pr = ((1.0 - p.timer / p.duration.max(0.01)) * core::f32::consts::PI).sin();
            lgx = px - 42 + (pr * 36.0) as i32;
            lgy = py - 24 - (pr * 82.0) as i32;
            lrx = (14.0 - pr * 3.0) as i32;
            lry = (14.0 - pr * 3.0) as i32;
            if alpha == 255 && pr > 0.3 {
                fb.line_a(px - 36, py - 20, lgx, lgy, glv_hi, 8, 120);
                fb.line_a(px - 36, py - 20, lgx, lgy, WHITE, 3, 150);
            }
        }
        FighterAction::PunchR => {
            let pr = ((1.0 - p.timer / p.duration.max(0.01)) * core::f32::consts::PI).sin();
            rgx = px + 42 - (pr * 36.0) as i32;
            rgy = py - 24 - (pr * 82.0) as i32;
            rrx = (14.0 - pr * 3.0) as i32;
            rry = (14.0 - pr * 3.0) as i32;
            if alpha == 255 && pr > 0.3 {
                fb.line_a(px + 36, py - 20, rgx, rgy, glv_hi, 8, 120);
                fb.line_a(px + 36, py - 20, rgx, rgy, WHITE, 3, 150);
            }
        }
        FighterAction::BodyL => {
            let pr = ((1.0 - p.timer / p.duration.max(0.01)) * core::f32::consts::PI).sin();
            lgx = px - 48 + (pr * 42.0) as i32;
            lgy = py - 12 - (pr * 44.0) as i32;
            lrx = (15.0 - pr * 2.0) as i32;
            lry = (15.0 - pr * 2.0) as i32;
            if alpha == 255 && pr > 0.25 {
                fb.line_a(px - 42, py - 8, lgx, lgy, 0xffc857, 8, 125);
                fb.line_a(px - 42, py - 8, lgx, lgy, WHITE, 3, 150);
            }
        }
        FighterAction::BodyR => {
            let pr = ((1.0 - p.timer / p.duration.max(0.01)) * core::f32::consts::PI).sin();
            rgx = px + 48 - (pr * 42.0) as i32;
            rgy = py - 12 - (pr * 44.0) as i32;
            rrx = (15.0 - pr * 2.0) as i32;
            rry = (15.0 - pr * 2.0) as i32;
            if alpha == 255 && pr > 0.25 {
                fb.line_a(px + 42, py - 8, rgx, rgy, 0xffc857, 8, 125);
                fb.line_a(px + 42, py - 8, rgx, rgy, WHITE, 3, 150);
            }
        }
        FighterAction::Special => {
            spec_glove = true;
            let pr = ((1.0 - p.timer / p.duration.max(0.01)) * core::f32::consts::PI).sin();
            rgx = px + 36 - (pr * 30.0) as i32;
            rgy = py - 12 - (pr * 98.0) as i32;
            rrx = (16.0 - pr * 3.0) as i32;
            rry = (16.0 - pr * 3.0) as i32;
            if alpha == 255 {
                fb.ellipse_a(rgx, rgy + 22, 16, 36, GOLD, 130);
                fb.ellipse_a(rgx, rgy + 16, 9, 26, GOLD_HI, 170);
                fb.rect_a(rgx - 2, rgy + 4, 4, 40, WHITE, 190);
            }
        }
        FighterAction::Hurt | FighterAction::Stun => {
            lgx = px - 48;
            lgy = py - 4;
            rgx = px + 48;
            rgy = py - 4;
        }
        _ => {
            let gb = ((g.global_time * 6.5).sin() * 2.5).round() as i32;
            lgy += gb;
            rgy -= gb;
        }
    }

    fb.line_a(px - 28, py - 12, lgx, lgy, OUTLINE, 12, alpha);
    fb.line_a(px - 28, py - 12, lgx, lgy, skin, 10, alpha);
    fb.line_a(px + 28, py - 12, rgx, rgy, OUTLINE, 12, alpha);
    fb.line_a(px + 28, py - 12, rgx, rgy, skin, 10, alpha);

    draw_boxing_glove(fb, lgx, lgy, lrx, lry, glv, glv_hi, glv_d, OUTLINE, 1, alpha);
    if spec_glove {
        draw_boxing_glove(fb, rgx, rgy, rrx, rry, GOLD, GOLD_HI, 0xa86e0c, OUTLINE, 1, alpha);
    } else {
        draw_boxing_glove(fb, rgx, rgy, rrx, rry, glv, glv_hi, glv_d, OUTLINE, 1, alpha);
    }
}

fn draw_player(fb: &mut Framebuffer, g: &Game, p: &Fighter, sx: i32, sy: i32, viewer_is_p2: bool) {
    if p.action == FighterAction::Down {
        return;
    }

    let mut px = 160 + sx;
    let mut py = 200 + ((g.global_time * 6.5).sin() * 2.0).round() as i32 + sy;

    if p.hit_jiggle > 0.0 {
        px += ((g.global_time * 120.0).sin() * p.hit_jiggle * 6.0).round() as i32;
    }

    let mut ghost_px = None;
    match p.action {
        FighterAction::DodgeL => {
            let curve = (p.timer / p.duration.max(0.01) * core::f32::consts::PI).sin();
            px -= (curve * 56.0) as i32;
            py += (curve * 10.0) as i32;
            ghost_px = Some(px + 18);
        }
        FighterAction::DodgeR => {
            let curve = (p.timer / p.duration.max(0.01) * core::f32::consts::PI).sin();
            px += (curve * 56.0) as i32;
            py += (curve * 10.0) as i32;
            ghost_px = Some(px - 18);
        }
        FighterAction::Hurt | FighterAction::Stun => {
            py += 14;
        }
        FighterAction::Block => {
            py += 5;
        }
        FighterAction::BodyL | FighterAction::BodyR => {
            py += 6;
        }
        FighterAction::PunchL | FighterAction::PunchR | FighterAction::Special => {
            let prog = 1.0 - p.timer / p.duration.max(0.01);
            let boost = if p.action == FighterAction::Special {
                18.0
            } else {
                8.0
            };
            py -= ((prog * core::f32::consts::PI).sin() * boost) as i32;
        }
        _ => {}
    }

    if let Some(gpx) = ghost_px {
        draw_player_body(fb, g, p, gpx, py, 80, viewer_is_p2);
    }
    draw_player_body(fb, g, p, px, py, 255, viewer_is_p2);
}

fn draw_particles(fb: &mut Framebuffer, g: &Game, sx: i32, sy: i32) {
    for p in g.particles.iter() {
        if p.life > 0.0 {
            let ratio = (p.life / p.max_life.max(0.01)).clamp(0.0, 1.0);
            let a = (ratio * 255.0) as u8;
            let px = (p.x * (W as f32 / 256.0)) as i32 + sx;
            let py = (p.y * (H as f32 / 192.0)) as i32 + sy;
            let sz = (p.size as i32 + 1).max(2);
            fb.rrect_out(px, py, sz, sz, p.color, OUTLINE, a);
        }
    }
}

fn draw_floaters(fb: &mut Framebuffer, g: &Game, sx: i32, sy: i32) {
    for f in g.floaters.iter() {
        if f.life > 0.0 {
            let mut buf = [0u8; 8];
            let label = match f.code {
                FLOAT_COUNTER => "CONTRA! +*",
                FLOAT_SPECIAL => "GANCHO *!",
                FLOAT_BLOCK => "DEFESA",
                FLOAT_DODGE => "ESQUIVA!",
                FLOAT_PERFECT => "PERFEITA!",
                FLOAT_GUARD_BREAK => "QUEBROU!",
                FLOAT_BODY => "CORPO!",
                FLOAT_FURY => "FURIA!",
                FLOAT_FEINT => "FINTA!",
                FLOAT_WRONG_SIDE => "LADO!",
                FLOAT_EXHAUST => "SEM FOLEGO",
                FLOAT_DOWN => "QUEDA!",
                FLOAT_ROSE => "LEVANTOU!",
                FLOAT_HEAVY => "PESADO!",
                FLOAT_STAND => "DE PE!",
                FLOAT_EMOTE_CLAP => "BOA!",
                FLOAT_EMOTE_FIRE => "FOGO!",
                FLOAT_EMOTE_SHOCK => "UOU!",
                FLOAT_COMBO => {
                    let v = f.val.min(99);
                    let mut len = 0;
                    if v >= 10 {
                        buf[len] = b'0' + (v / 10);
                        len += 1;
                    }
                    buf[len] = b'0' + (v % 10);
                    buf[len + 1] = b'X';
                    buf[len + 2] = b'!';
                    core::str::from_utf8(&buf[..len + 3]).unwrap_or("3X!")
                }
                _ => "",
            };
            if !label.is_empty() {
                let fx = (f.x * (W as f32 / 256.0)) as i32 + sx;
                let fy = (f.y * (H as f32 / 192.0)) as i32 + sy;
                fb.text(label, fx, fy, f.color, f.scale as i32, 1, Some(OUTLINE));
            }
        }
    }
}
