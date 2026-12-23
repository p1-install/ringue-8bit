use crate::font::{glyph, H, W};
use ringue_core::*;

pub struct Framebuffer {
    pub data: [u8; W * H * 4],
}

impl Framebuffer {
    pub const fn new() -> Self {
        Self {
            data: [0; W * H * 4],
        }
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
            let a = alpha as u32;
            let inv = 255 - a;
            self.data[idx] = ((sr * a + self.data[idx] as u32 * inv) / 255) as u8;
            self.data[idx + 1] = ((sg * a + self.data[idx + 1] as u32 * inv) / 255) as u8;
            self.data[idx + 2] = ((sb * a + self.data[idx + 2] as u32 * inv) / 255) as u8;
            self.data[idx + 3] = 255;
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

    pub fn line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: u32, thick: i32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.rect(x0, y0, thick, thick, color);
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

    pub fn text(&mut self, s: &str, x: i32, y: i32, color: u32, scale: i32, align: u8, shadow: Option<u32>) {
        let count = s.chars().count() as i32;
        let tw = (count * 5 * scale - scale).max(0);
        let sx = match align {
            1 => x - tw / 2,
            2 => x - tw,
            _ => x,
        };
        if let Some(sh) = shadow {
            for (i, ch) in s.chars().enumerate() {
                let g = glyph(ch);
                let gx = sx + i as i32 * 5 * scale + scale;
                for r in 0..5 {
                    for c in 0..4 {
                        if (g[r] & (1 << (3 - c))) != 0 {
                            self.rect(gx + c * scale, y + r as i32 * scale + scale, scale, scale, sh);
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

pub fn render_game(fb: &mut Framebuffer, g: &Game) {
    let mut sx = 0i32;
    let mut sy = 0i32;
    if g.shake_time > 0.0 && g.shake_mag > 0.0 {
        let t = g.global_time * 90.0;
        sx = (t.sin() * g.shake_mag).round() as i32;
        sy = ((t * 1.37).cos() * g.shake_mag).round() as i32;
    }

    draw_arena(fb, g, sx, sy);

    if g.state == GameState::Title {
        draw_opponent(fb, g, sx, sy + 36);
    } else {
        draw_opponent(fb, g, sx, sy);
        draw_player(fb, g, sx, sy);
    }

    draw_particles(fb, g, sx, sy);
    draw_floaters(fb, g, sx, sy);

    if g.state != GameState::Title {
        draw_hud(fb, g);
    }
    draw_overlay(fb, g);

    // Subtle CRT scanlines
    let mut y = 0;
    while y < H as i32 {
        fb.rect_a(0, y, W as i32, 1, 0x000000, 24);
        y += 2;
    }

    if g.flash_alpha > 0.0 {
        let a = (g.flash_alpha.clamp(0.0, 1.0) * 255.0) as u8;
        fb.rect_a(0, 0, W as i32, H as i32, g.flash_color, a);
    }
}

fn draw_arena(fb: &mut Framebuffer, g: &Game, ox: i32, oy: i32) {
    let prof = g.profile();
    let (bg0, bg1, bg2) = match prof.style {
        BoxerStyle::Raio => (0x0c081c, 0x160e33, 0x22154a),
        BoxerStyle::Martelo => (0x14080e, 0x210c16, 0x331320),
        BoxerStyle::Pedrada => (0x090b18, 0x0e1126, 0x151936),
    };
    fb.rect(0, 0, W as i32, 24, bg0);
    fb.rect(0, 24, W as i32, 22, bg1);
    fb.rect(0, 46, W as i32, 28, bg2);

    // Overhead spotlight cone
    for y in 20..146 {
        let t = (y - 20) as f32 / 126.0;
        let half = (36.0 + t * 66.0) as i32;
        fb.rect_a(128 - half + ox, y + oy, half * 2, 1, 0xfff2b9, 14);
    }
    fb.rect(96 + ox, 18 + oy, 12, 3, 0xfff5cc);
    fb.rect(148 + ox, 18 + oy, 12, 3, 0xfff5cc);

    // Crowd
    let shirts: [u32; 6] = [0x2d3561, 0x453257, 0x264653, 0x52323d, 0x3a4f41, 0x4b3b2b];
    let skins: [u32; 4] = [0xd89f78, 0xb87c56, 0x8d5535, 0xe6b898];
    let bounce_spd = 3.2 + g.crowd_excite * 9.0;
    for row in 0..3i32 {
        for i in 0..24i32 {
            let phase = (i * 13 + row * 7) as f32 * 0.7;
            let bob = ((g.global_time * bounce_spd + phase).sin() * (0.6 + g.crowd_excite * 2.2)).round() as i32;
            let cx = i * 11 + (row % 2) * 5 + ox;
            let cy = 38 + row * 12 + bob + oy;
            let shirt = shirts[((i * 7 + row * 3) as usize) % shirts.len()];
            let skin = skins[((i * 5 + row * 2) as usize) % skins.len()];
            fb.rect(cx, cy + 5, 8, 8, shirt);
            fb.rect(cx + 2, cy, 4, 5, skin);
            if g.crowd_excite > 0.45 && ((i + (g.global_time * 6.0) as i32) % 3 == 0) {
                fb.rect(cx - 1, cy - 2, 2, 6, shirt);
                fb.rect(cx + 7, cy - 2, 2, 6, shirt);
            }
        }
    }

    // Periodic camera flashes
    let tick = (g.global_time * 12.0) as u32;
    let fx = ((tick.wrapping_mul(73) + 19) % 240 + 8) as i32;
    let fy = (36 + (tick.wrapping_mul(41) % 38)) as i32;
    if tick % 4 == 0 {
        fb.rect_a(fx - 2, fy - 2, 5, 5, 0xffffff, 120);
        fb.rect(fx - 1, fy - 1, 3, 3, 0xffffff);
    }

    // Ring apron
    fb.rect(0, 74, W as i32, 118, 0x0b0e1e);

    // Perspective mat trapezoid
    let mat_outer = match prof.style {
        BoxerStyle::Raio => 0x2a2468,
        BoxerStyle::Martelo => 0x5c1d2b,
        BoxerStyle::Pedrada => 0x1d4d6e,
    };
    let mat_inner = match prof.style {
        BoxerStyle::Raio => 0x3b3391,
        BoxerStyle::Martelo => 0x7d293b,
        BoxerStyle::Pedrada => 0x25608a,
    };
    for y in 92..192i32 {
        let t = (y - 92) as f32 / 100.0;
        let x0 = (22.0 - t * 22.0) as i32 + ox;
        let x1 = (234.0 + t * 22.0) as i32 + ox;
        fb.rect(x0, y + oy, x1 - x0, 1, mat_outer);
        if y >= 96 {
            let ix0 = (32.0 - t * 26.0) as i32 + ox;
            let ix1 = (224.0 + t * 26.0) as i32 + ox;
            fb.rect(ix0, y + oy, ix1 - ix0, 1, mat_inner);
        }
    }
    fb.rect(28 + ox, 95 + oy, 200, 2, 0xdce7f5);
    fb.rect_a(88 + ox, 128 + oy, 80, 2, 0xffffff, 36);
    fb.rect_a(108 + ox, 134 + oy, 40, 2, 0xffffff, 36);

    // Corner posts
    fb.rect(18 + ox, 60 + oy, 8, 38, 0xd62839);
    fb.rect(20 + ox, 60 + oy, 2, 38, 0xff7583);
    fb.rect(16 + ox, 58 + oy, 12, 4, 0x22263d);
    fb.rect(230 + ox, 60 + oy, 8, 38, 0x2864d6);
    fb.rect(232 + ox, 60 + oy, 2, 38, 0x75aaff);
    fb.rect(228 + ox, 58 + oy, 12, 4, 0x22263d);

    // Ropes
    let rb = ((g.global_time * 18.0).sin() * g.shake_mag * 0.35).round() as i32;
    let rope_ys = [66, 76, 86];
    let rope_cols = [0xe63946u32, 0xf2f5ff, 0x2b70e8];
    for i in 0..3 {
        let ry = rope_ys[i] + if i == 1 { rb } else { 0 } + oy;
        fb.rect(26 + ox, ry, 204, 2, rope_cols[i]);
        fb.rect_a(26 + ox, ry + 2, 204, 1, 0x000000, 90);
        fb.line(22 + ox, rope_ys[i] + oy, ox, rope_ys[i] + 26 + i as i32 * 8 + oy, rope_cols[i], 2);
        fb.line(234 + ox, rope_ys[i] + oy, 255 + ox, rope_ys[i] + 26 + i as i32 * 8 + oy, rope_cols[i], 2);
    }
}

fn draw_glove(fb: &mut Framebuffer, x: i32, y: i32, size: i32, color: u32, dark: u32) {
    fb.rect(x, y, size, size - 2, color);
    fb.rect_a(x + 2, y + 2, (size - 8).max(4), 3, 0xffffff, 100);
    fb.rect(x, y + size - 4, size, 4, dark);
    fb.rect(x + 2, y + size, size - 4, 4, 0xffffff);
}

fn draw_dizzy_stars(fb: &mut Framebuffer, cx: i32, cy: i32, count: usize, t: f32) {
    for i in 0..count {
        let ang = t * 6.0 + (i as f32 * core::f32::consts::TAU) / count as f32;
        let sx = cx + (ang.cos() * 14.0) as i32;
        let sy = cy + (ang.sin() * 4.0) as i32;
        fb.rect(sx - 2, sy - 2, 4, 4, if i % 2 == 0 { 0xffd447 } else { 0xffffff });
    }
}

fn draw_opponent(fb: &mut Framebuffer, g: &Game, sx: i32, sy: i32) {
    let d = g.profile();
    let p = &g.p2;
    let is_hit = p.hit_flash > 0.0;
    let bob = if p.action == FighterAction::Idle {
        ((g.global_time * 6.0).sin() * 2.0).round() as i32
    } else {
        0
    };
    let mut ox = 128 + sx;
    let mut oy = 104 + bob.abs() + sy;

    fb.rect_a(ox - 24, 126 + sy, 48, 8, 0x000000, 90);

    if p.action == FighterAction::Down {
        let fall = (p.timer * 3.5).clamp(0.0, 1.0);
        let dy = 114 + (fall * 10.0) as i32 + sy;
        fb.rect_a(100 + sx, dy + 8, 56, 10, 0x000000, 105);
        fb.rect(104 + sx, dy, 18, 8, d.skin_dark);
        fb.rect(116 + sx, dy - 1, 14, 10, d.shorts);
        fb.rect(128 + sx, dy - 2, 16, 11, d.skin);
        fb.rect(144 + sx, dy - 3, 12, 10, d.skin);
        fb.rect(146 + sx, dy - 5, 10, 4, d.hair);
        draw_dizzy_stars(fb, 150 + sx, dy - 11, 2, g.global_time);
        return;
    }

    match p.action {
        FighterAction::Hit => {
            ox += p.hit_side as i32 * 8;
            oy -= 3;
        }
        FighterAction::DodgeL => {
            let curve = (p.timer / p.duration.max(0.01) * core::f32::consts::PI).sin();
            ox -= (curve * 28.0) as i32;
        }
        FighterAction::DodgeR => {
            let curve = (p.timer / p.duration.max(0.01) * core::f32::consts::PI).sin();
            ox += (curve * 28.0) as i32;
        }
        FighterAction::Telegraph => {
            let t = 1.0 - p.timer / p.duration.max(0.01);
            match p.attack_type {
                AttackType::HookL => ox += (t * 14.0) as i32,
                AttackType::HookR => ox -= (t * 14.0) as i32,
                AttackType::Upper => oy += (t * 10.0) as i32,
                _ => oy -= (t * 5.0) as i32,
            }
        }
        FighterAction::Attack | FighterAction::PunchL | FighterAction::PunchR | FighterAction::Special => {
            oy += 10;
        }
        FighterAction::Stun | FighterAction::Recover => {
            ox += ((g.global_time * 14.0).sin() * 3.0) as i32;
            oy += 3;
        }
        _ => {
            if is_hit {
                ox += p.hit_side as i32 * 6;
                oy -= 2;
            }
        }
    }

    let skin = if is_hit { 0xfff2d6 } else { d.skin };
    let skin_d = if is_hit { 0xffd48a } else { d.skin_dark };
    let shorts = if is_hit { 0xffffff } else { d.shorts };
    let gloves = if is_hit { 0xfff8cc } else { d.gloves };
    let glove_d = if is_hit { 0xffd447 } else { d.glove_dark };

    // Legs & Boots
    fb.rect(ox - 18, oy, 12, 22, skin_d);
    fb.rect(ox + 6, oy, 12, 22, skin_d);
    fb.rect(ox - 20, oy + 18, 14, 7, d.trim);
    fb.rect(ox + 6, oy + 18, 14, 7, d.trim);
    fb.rect(ox - 20, oy + 22, 14, 3, 0x1a1c2c);
    fb.rect(ox + 6, oy + 22, 14, 3, 0x1a1c2c);

    // Shorts
    fb.rect(ox - 20, oy - 14, 40, 18, shorts);
    fb.rect(ox - 20, oy - 16, 40, 4, d.trim);
    fb.rect(
        ox - 5,
        oy - 16,
        10,
        5,
        if d.style == BoxerStyle::Martelo { 0xffd447 } else { 0xffffff },
    );
    fb.rect(ox - 2, oy - 4, 4, 8, d.trim);

    // Torso
    fb.rect(ox - 22, oy - 42, 44, 28, skin);
    fb.rect(ox - 24, oy - 40, 48, 18, skin);
    fb.rect(ox - 22, oy - 24, 4, 10, skin_d);
    fb.rect(ox + 18, oy - 24, 4, 10, skin_d);
    fb.rect(ox - 8, oy - 32, 16, 2, skin_d);
    fb.rect(ox - 2, oy - 28, 4, 10, skin_d);
    fb.rect(ox - 9, oy - 22, 18, 1, skin_d);

    // Head
    fb.rect(ox - 6, oy - 48, 12, 7, skin_d);
    let hx = ox + if is_hit { p.hit_side as i32 * 4 } else { 0 };
    fb.rect(hx - 11, oy - 68, 22, 22, skin);
    fb.rect(hx - 14, oy - 61, 3, 6, skin_d);
    fb.rect(hx + 11, oy - 61, 3, 6, skin_d);

    match d.style {
        BoxerStyle::Pedrada => {
            fb.rect(hx - 12, oy - 73, 24, 7, d.hair);
            fb.rect(hx - 8, oy - 77, 5, 5, d.hair);
            fb.rect(hx + 1, oy - 76, 5, 4, d.hair);
            fb.rect(hx - 6, oy - 54, 12, 3, d.hair);
        }
        BoxerStyle::Raio => {
            fb.rect(hx - 12, oy - 73, 24, 8, d.hair);
            fb.rect(hx - 12, oy - 65, 24, 4, d.trim);
            let tail = ((g.global_time * 10.0).sin() * 3.0) as i32;
            fb.rect(hx + 11, oy - 65 + tail, 7, 3, d.trim);
            fb.rect(hx + 15, oy - 62 + tail, 6, 3, d.trim);
        }
        BoxerStyle::Martelo => {
            fb.rect(hx - 11, oy - 70, 22, 3, d.hair);
            fb.rect(hx - 10, oy - 55, 20, 9, d.hair);
            fb.rect(hx - 5, oy - 53, 10, 3, 0xffffff);
        }
    }

    // Face
    if p.action == FighterAction::Stun || is_hit || p.action == FighterAction::Hit {
        fb.rect(hx - 7, oy - 61, 4, 2, 0x1a1514);
        fb.rect(hx + 3, oy - 61, 4, 2, 0x1a1514);
        fb.rect(hx - 4, oy - 52, 8, 4, 0x2b1318);
    } else if p.action == FighterAction::Telegraph {
        fb.rect(hx - 7, oy - 61, 4, 3, 0xffffff);
        fb.rect(hx + 3, oy - 61, 4, 3, 0xffffff);
        fb.rect(hx - 6, oy - 60, 2, 2, 0xff2d46);
        fb.rect(hx + 4, oy - 60, 2, 2, 0xff2d46);
        fb.rect(hx - 8, oy - 64, 6, 2, d.hair);
        fb.rect(hx + 2, oy - 64, 6, 2, d.hair);
        fb.rect(hx - 5, oy - 52, 10, 4, 0x3b151a);
    } else {
        fb.rect(hx - 7, oy - 61, 4, 3, 0xffffff);
        fb.rect(hx + 3, oy - 61, 4, 3, 0xffffff);
        fb.rect(hx - 6, oy - 60, 2, 2, 0x1a1514);
        fb.rect(hx + 4, oy - 60, 2, 2, 0x1a1514);
        fb.rect(hx - 7, oy - 64, 5, 2, d.hair);
        fb.rect(hx + 2, oy - 64, 5, 2, d.hair);
    }

    // Gloves
    let mut lgx = -26i32;
    let mut lgy = -28i32;
    let mut lgs = 16i32;
    let mut rgx = 10i32;
    let mut rgy = -28i32;
    let mut rgs = 16i32;

    if (p.guarding && p.action == FighterAction::Idle) || p.action == FighterAction::Block {
        lgx = -16;
        lgy = -52;
        rgx = 0;
        rgy = -52;
    } else if p.action == FighterAction::Stun || p.action == FighterAction::Recover {
        lgx = -34;
        lgy = -12;
        rgx = 18;
        rgy = -12;
    } else if p.action == FighterAction::Telegraph {
        let t = 1.0 - p.timer / p.duration.max(0.01);
        match p.attack_type {
            AttackType::JabL => {
                lgx = -30;
                lgy = -40 - (t * 12.0) as i32;
            }
            AttackType::JabR => {
                rgx = 16;
                rgy = -40 - (t * 12.0) as i32;
            }
            AttackType::HookL => {
                rgx = 26 + (t * 10.0) as i32;
                rgy = -38 - (t * 6.0) as i32;
            }
            AttackType::HookR => {
                lgx = -42 - (t * 10.0) as i32;
                lgy = -38 - (t * 6.0) as i32;
            }
            AttackType::Upper => {
                rgx = 14;
                rgy = -6 + (t * 12.0) as i32;
                lgy = -46;
            }
        }
    } else if matches!(
        p.action,
        FighterAction::Attack | FighterAction::PunchL | FighterAction::PunchR | FighterAction::Special
    ) {
        if matches!(p.attack_type, AttackType::JabL | AttackType::HookR) || p.action == FighterAction::PunchL {
            lgx = -10;
            lgy = -14;
            lgs = 24;
        } else {
            rgx = -8;
            rgy = -14;
            rgs = 24;
        }
    } else {
        let gbob = ((g.global_time * 6.0 + 1.0).sin() * 3.0).round() as i32;
        lgy = -30 + gbob;
        rgy = -30 - gbob;
    }

    draw_glove(fb, ox + lgx, oy + lgy, lgs, gloves, glove_d);
    draw_glove(fb, ox + rgx, oy + rgy, rgs, gloves, glove_d);

    if p.action == FighterAction::Telegraph {
        let blink = ((g.global_time * 24.0) as i32) % 2 == 0;
        let fx = ox + match p.attack_type {
            AttackType::JabR | AttackType::HookL | AttackType::Upper => 28,
            _ => -34,
        };
        let fy = oy + if p.attack_type == AttackType::Upper { -24 } else { -56 };
        let c0 = if blink { 0xffd447 } else { 0xffffff };
        let c1 = if blink { 0xffd447 } else { 0xffea8a };
        fb.rect(fx - 4, fy - 4, 10, 10, c0);
        fb.rect(fx - 2, fy - 8, 6, 18, c1);
        fb.rect(fx - 8, fy - 2, 18, 6, c1);
        fb.text("!", fx + 1, fy - 3, 0xb82500, 1, 1, None);
    }

    if p.action == FighterAction::Stun || p.action == FighterAction::Recover {
        draw_dizzy_stars(fb, ox, oy - 78, 3, g.global_time);
    }
}

fn draw_player(fb: &mut Framebuffer, g: &Game, sx: i32, sy: i32) {
    let p = &g.p1;
    if p.action == FighterAction::Down {
        fb.text("NOCAUTE!", 128, 152, 0xff4f64, 2, 1, Some(0x000000));
        return;
    }

    let mut px = 128 + sx;
    let mut py = 152 + ((g.global_time * 7.0).sin() * 1.5).round() as i32 + sy;
    let exhausted = p.exhaust_timer > 0.0;

    match p.action {
        FighterAction::DodgeL => {
            let curve = (p.timer / p.duration.max(0.01) * core::f32::consts::PI).sin();
            px -= (curve * 42.0) as i32;
            py += (curve * 8.0) as i32;
        }
        FighterAction::DodgeR => {
            let curve = (p.timer / p.duration.max(0.01) * core::f32::consts::PI).sin();
            px += (curve * 42.0) as i32;
            py += (curve * 8.0) as i32;
        }
        FighterAction::Hurt => {
            px += ((g.global_time * 40.0).sin() * 5.0) as i32;
            py += 10;
        }
        FighterAction::Block => {
            py += 4;
        }
        FighterAction::PunchL | FighterAction::PunchR | FighterAction::Special => {
            let prog = 1.0 - p.timer / p.duration.max(0.01);
            let boost = if p.action == FighterAction::Special { 14.0 } else { 6.0 };
            py -= ((prog * core::f32::consts::PI).sin() * boost) as i32;
        }
        _ => {}
    }

    let skin = if exhausted {
        0x8d99e6
    } else if p.action == FighterAction::Hurt {
        0xff9aa8
    } else {
        0xd6976c
    };
    let skin_d = if exhausted { 0x5e6ab0 } else { 0xa86942 };

    // Shorts
    fb.rect(px - 16, py + 18, 32, 22, 0x1f5be6);
    fb.rect(px - 16, py + 16, 32, 4, 0xffd447);
    fb.rect(px - 10, py + 20, 2, 18, 0xffd447);
    fb.rect(px + 8, py + 20, 2, 18, 0xffd447);

    // Back / Torso
    fb.rect(px - 16, py - 6, 32, 24, skin);
    fb.rect(px - 18, py - 4, 36, 14, skin);
    fb.rect(px - 12, py, 24, 14, skin_d);
    fb.rect(px - 2, py - 2, 4, 18, 0xb5744a);

    // Head from behind (rounded crown)
    fb.rect(px - 8, py - 25, 16, 1, 0x231b17);
    fb.rect(px - 9, py - 24, 18, 18, 0x231b17);
    fb.rect(px - 10, py - 21, 20, 12, 0x1a1411);
    fb.rect(px - 9, py - 9, 18, 4, skin_d);

    if exhausted && ((g.global_time * 8.0) as i32) % 2 == 0 {
        fb.rect(px - 14, py - 18, 2, 4, 0x4de2ff);
        fb.rect(px + 13, py - 15, 2, 4, 0x4de2ff);
    }

    let mut lgx = -34i32;
    let mut lgy = -4i32;
    let mut lsize = 18i32;
    let mut rgx = 16i32;
    let mut rgy = -4i32;
    let mut rsize = 18i32;

    match p.action {
        FighterAction::Block => {
            lgx = -20;
            lgy = -24;
            rgx = 2;
            rgy = -24;
        }
        FighterAction::PunchL => {
            let pr = ((1.0 - p.timer / p.duration.max(0.01)) * core::f32::consts::PI).sin();
            lgx = -34 + (pr * 26.0) as i32;
            lgy = -4 - (pr * 68.0) as i32;
            lsize = 18 - (pr * 4.0) as i32;
        }
        FighterAction::PunchR => {
            let pr = ((1.0 - p.timer / p.duration.max(0.01)) * core::f32::consts::PI).sin();
            rgx = 16 - (pr * 26.0) as i32;
            rgy = -4 - (pr * 68.0) as i32;
            rsize = 18 - (pr * 4.0) as i32;
        }
        FighterAction::Special => {
            let pr = ((1.0 - p.timer / p.duration.max(0.01)) * core::f32::consts::PI).sin();
            rgx = 12 - (pr * 22.0) as i32;
            rgy = 4 - (pr * 84.0) as i32;
            rsize = 20 - (pr * 4.0) as i32;
            fb.rect_a(px + rgx + 2, py + rgy + 10, 14, 28, 0xffd447, 140);
            fb.rect_a(px + rgx + 5, py + rgy + 16, 8, 22, 0xffffff, 165);
        }
        FighterAction::Hurt => {
            lgx = -38;
            lgy = 6;
            rgx = 20;
            rgy = 6;
        }
        _ => {}
    }

    draw_glove(fb, px + lgx, py + lgy, lsize, 0xe63946, 0x9e1c28);
    if p.action == FighterAction::Special {
        draw_glove(fb, px + rgx, py + rgy, rsize, 0xffd447, 0xb88618);
    } else {
        draw_glove(fb, px + rgx, py + rgy, rsize, 0xe63946, 0x9e1c28);
    }
}

fn draw_particles(fb: &mut Framebuffer, g: &Game, sx: i32, sy: i32) {
    for p in g.particles.iter() {
        if p.life > 0.0 {
            let a = ((p.life / p.max_life.max(0.01)).clamp(0.0, 1.0) * 255.0) as u8;
            fb.rect_a(p.x as i32 + sx, p.y as i32 + sy, p.size as i32, p.size as i32, p.color, a);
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
                FLOAT_EXHAUST => "CANSADO!",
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
                fb.text(label, f.x as i32 + sx, f.y as i32 + sy, f.color, f.scale as i32, 1, Some(0x090b18));
            }
        }
    }
}

fn draw_bar(fb: &mut Framebuffer, x: i32, y: i32, w: i32, h: i32, ratio: f32, fill: u32, reverse: bool) {
    let r = ratio.clamp(0.0, 1.0);
    fb.rect(x - 1, y - 1, w + 2, h + 2, 0xf3f5ff);
    fb.rect(x, y, w, h, 0x1a1d33);
    let fw = (w as f32 * r).round() as i32;
    if reverse {
        fb.rect(x + w - fw, y, fw, h, fill);
    } else {
        fb.rect(x, y, fw, h, fill);
    }
}

fn fmt_u32(mut v: u32, digits: usize, out: &mut [u8]) -> &str {
    for i in (0..digits).rev() {
        out[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    core::str::from_utf8(&out[..digits]).unwrap_or("00")
}

fn draw_hud(fb: &mut Framebuffer, g: &Game) {
    fb.rect(0, 0, W as i32, 32, 0x090b18);
    fb.rect(0, 31, W as i32, 1, 0x3d4373);

    fb.text("VOCE", 6, 4, 0x4de2ff, 1, 0, None);
    let hp_r = g.p1.hp / g.p1.max_hp;
    let hp_col = if hp_r > 0.45 { 0x4ef08a } else if hp_r > 0.22 { 0xffd447 } else { 0xff4f64 };
    draw_bar(fb, 6, 12, 82, 7, hp_r, hp_col, false);
    draw_bar(
        fb,
        6,
        22,
        54,
        4,
        g.p1.stamina / g.p1.max_stamina,
        if g.p1.exhaust_timer > 0.0 { 0xa366ff } else { 0x4de2ff },
        false,
    );
    for i in 0..3 {
        fb.text("*", 65 + i as i32 * 8, 21, if i < g.p1.stars { 0xffd447 } else { 0x2a2e4d }, 1, 0, None);
    }

    // Center clock box
    fb.rect(98, 2, 60, 29, 0x171b33);
    fb.rect(98, 2, 60, 1, 0xffd447);
    let mut rbuf = [b'R', b'1', b'/', b'3'];
    rbuf[1] = b'0' + g.round.min(9);
    rbuf[3] = b'0' + g.max_rounds.min(9);
    fb.text(core::str::from_utf8(&rbuf).unwrap_or("R1/3"), 128, 5, 0xffd447, 1, 1, None);

    let secs = g.round_time.max(0.0).ceil() as u32;
    let mut tbuf = [b'0', b':', b'0', b'0'];
    tbuf[0] = b'0' + ((secs / 60).min(9) as u8);
    let s = secs % 60;
    tbuf[2] = b'0' + ((s / 10) as u8);
    tbuf[3] = b'0' + ((s % 10) as u8);
    fb.text(
        core::str::from_utf8(&tbuf).unwrap_or("0:00"),
        128,
        14,
        if secs <= 10 { 0xff4f64 } else { 0xffffff },
        1,
        1,
        None,
    );
    let mut sbuf = [0u8; 5];
    fb.text(fmt_u32(g.score.min(99999), 5, &mut sbuf), 128, 23, 0xa6add6, 1, 1, None);

    let right_name = match g.mode {
        MODE_LOCAL_2P => "P2",
        MODE_ONLINE => "RIVAL",
        _ => g.profile().name,
    };
    fb.text(right_name, 250, 4, 0xff8090, 1, 2, None);
    draw_bar(fb, 168, 12, 82, 7, g.p2.hp / g.p2.max_hp, 0xff4f64, true);
    fb.text("KD:", 210, 22, 0xa6add6, 1, 2, None);
    for i in 0..3 {
        fb.rect(215 + i as i32 * 11, 22, 7, 5, if i < g.p2.knockdowns { 0xffd447 } else { 0x2a2e4d });
    }
}

fn draw_overlay(fb: &mut Framebuffer, g: &Game) {
    match g.state {
        GameState::Title => {
            fb.rect_a(0, 0, W as i32, 56, 0x090b18, 200);
            fb.rect(0, 56, W as i32, 2, 0x3d4373);
            fb.rect_a(0, 126, W as i32, 66, 0x090b18, 175);

            fb.text("RINGUE", 128, 10, 0xffd447, 4, 1, Some(0x8f2d00));
            fb.text("8-BIT RUST", 128, 36, 0x4de2ff, 2, 1, Some(0x1b0010));
            draw_glove(fb, 20, 16, 18, 0xe63946, 0x9e1c28);
            draw_glove(fb, 218, 16, 18, 0x4de2ff, 0x1b7fb0);

            fb.rect_a(34, 126, 188, 22, 0x121428, 235);
            fb.rect(34, 126, 188, 2, 0xffd447);
            fb.rect(34, 146, 188, 2, 0xffd447);
            fb.text("PEDRADA - RAIO - MARTELO", 128, 134, 0xffffff, 1, 1, None);

            if ((g.global_time * 2.5) as i32) % 2 == 0 {
                fb.rect(52, 154, 152, 20, 0xffd447);
                fb.text("TOQUE OU ENTER", 128, 161, 0x121324, 1, 1, None);
            }
            fb.text("WASM ULTRA LEVE", 128, 180, 0x8d96cc, 1, 1, None);
        }
        GameState::Intro => {
            fb.rect_a(36, 66, 184, 62, 0x090b18, 225);
            fb.rect(36, 66, 184, 2, 0xffd447);
            fb.rect(36, 126, 184, 2, 0xffd447);
            let title = if g.mode == MODE_LOCAL_2P {
                "P1 VS P2 LOCAL"
            } else if g.mode == MODE_ONLINE {
                "DUELO ONLINE"
            } else {
                g.profile().full_name
            };
            fb.text(title, 128, 76, 0xff8090, 1, 1, None);
            let rec = if g.mode == MODE_ARCADE { g.profile().record } else { "PVP" };
            fb.text(rec, 128, 86, 0xa6add6, 1, 1, None);
            let mut rbuf = [b'R', b'O', b'U', b'N', b'D', b' ', b'1'];
            rbuf[6] = b'0' + g.round.min(9);
            let main = if g.state_timer > 0.7 {
                core::str::from_utf8(&rbuf).unwrap_or("ROUND 1")
            } else {
                "LUTE!"
            };
            fb.text(main, 128, 100, if g.state_timer > 0.7 { 0xffd447 } else { 0x4ef08a }, 2, 1, Some(0x000000));
            fb.text(g.profile().tip, 128, 116, 0x4de2ff, 1, 1, None);
        }
        GameState::OppDown => {
            if g.ref_count > 0 {
                let mut b = [0u8; 2];
                let s = if g.ref_count >= 10 { "10" } else { b[0] = b'0' + g.ref_count; core::str::from_utf8(&b[..1]).unwrap_or("1") };
                fb.text(s, 128, 56, 0xffd447, 5, 1, Some(0x090b18));
            }
        }
        GameState::PlayerDown => {
            fb.rect_a(28, 58, 200, 68, 0x090b18, 220);
            fb.rect(28, 58, 200, 2, 0xff4f64);
            let mut b = [0u8; 2];
            let s = if g.ref_count == 0 {
                "!"
            } else if g.ref_count >= 10 {
                "10"
            } else {
                b[0] = b'0' + g.ref_count;
                core::str::from_utf8(&b[..1]).unwrap_or("1")
            };
            fb.text(s, 128, 66, 0xff4f64, 4, 1, Some(0x000000));
            if g.p1.round_kds < 3 {
                fb.text("APERTE ESPACO / SOCO!", 128, 96, 0xffd447, 1, 1, None);
                draw_bar(fb, 58, 108, 140, 8, g.mash_progress / 100.0, 0x4ef08a, false);
            } else {
                fb.text("3 QUEDAS - TKO!", 128, 100, 0xff4f64, 1, 1, None);
            }
        }
        GameState::RoundEnd => {
            fb.rect_a(44, 72, 168, 48, 0x090b18, 230);
            fb.rect(44, 72, 168, 2, 0x4de2ff);
            fb.text("FIM DO ROUND", 128, 84, 0x4de2ff, 1, 1, None);
            fb.text("DESCANSO...", 128, 98, 0xffffff, 1, 1, None);
        }
        GameState::WinBout => {
            fb.rect_a(26, 48, 204, 96, 0x090b18, 235);
            fb.rect(26, 48, 204, 2, 0x4ef08a);
            fb.rect(26, 142, 204, 2, 0x4ef08a);
            fb.text("NOCAUTE!", 128, 60, 0xffd447, 3, 1, Some(0x000000));
            fb.text("VITORIA NO RINGUE", 128, 88, 0x4ef08a, 1, 1, None);
            let mut sbuf = [0u8; 5];
            fb.text(fmt_u32(g.score.min(99999), 5, &mut sbuf), 128, 102, 0xffffff, 1, 1, None);
            if ((g.global_time * 3.0) as i32) % 2 == 0 {
                fb.text("ENTER / TOQUE P/ CONTINUAR", 128, 126, 0xffd447, 1, 1, None);
            }
        }
        GameState::Champion => {
            fb.rect_a(20, 40, 216, 112, 0x090b18, 240);
            fb.rect(20, 40, 216, 3, 0xffd447);
            fb.rect(20, 149, 216, 3, 0xffd447);
            fb.text("CAMPEAO!", 128, 54, 0xffd447, 3, 1, Some(0x8f2d00));
            fb.text("CINTURAO DE OURO", 128, 84, 0x4ef08a, 1, 1, None);
            let mut sbuf = [0u8; 5];
            fb.text(fmt_u32(g.score.min(99999), 5, &mut sbuf), 128, 100, 0xffffff, 1, 1, None);
            if ((g.global_time * 3.0) as i32) % 2 == 0 {
                fb.text("ENTER / TOQUE P/ RECOMECAR", 128, 130, 0xffd447, 1, 1, None);
            }
        }
        GameState::GameOver => {
            fb.rect_a(34, 54, 188, 86, 0x090b18, 235);
            fb.rect(34, 54, 188, 2, 0xff4f64);
            fb.text("FIM DE LUTA", 128, 68, 0xff4f64, 2, 1, Some(0x000000));
            let mut sbuf = [0u8; 5];
            fb.text(fmt_u32(g.score.min(99999), 5, &mut sbuf), 128, 96, 0xa6add6, 1, 1, None);
            if ((g.global_time * 3.0) as i32) % 2 == 0 {
                fb.text("ENTER / TOQUE P/ REVANCHE", 128, 120, 0xffd447, 1, 1, None);
            }
        }
        _ => {}
    }

    if g.paused {
        fb.rect_a(64, 78, 128, 36, 0x090b18, 235);
        fb.rect(64, 78, 128, 2, 0xffd447);
        fb.text("PAUSADO", 128, 90, 0xffd447, 2, 1, None);
    }
}
