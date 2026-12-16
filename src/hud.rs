//! Glyph spacing and small-type coverage adapted from Rimewatch.
use crate::{quest::*, Walk};
use exact_game_2d::{Atlas, HudRect, HudSprite};
use exact_game_core::{math::Vec2, ViewTick};
type Ink = [u8; 4];
const IVORY: Ink = [255, 251, 231, 255];
const GOLD: Ink = [255, 218, 139, 255];

const DARK: Ink = [6, 15, 23, 214];
const MASK: &[u8] = include_bytes!("../assets/letters.bin");
pub fn atlas() -> Atlas {
    let mut data = vec![0; 2048 * 1024 * 4];
    for (row, line) in MASK[192..].chunks_exact(1024).enumerate() {
        let start = row * 2048 * 4;
        for (pixel, &alpha) in data[start..].chunks_exact_mut(4).zip(line) {
            pixel.copy_from_slice(&[255, 255, 255, alpha]);
        }
    }
    // Smaller type and compass marks get a coverage-filtered copy.
    for y in 0..448 {
        for x in 0..512 {
            let at = 192 + 2048 * y + 2 * x;
            let alpha = [0, 1, 1024, 1025]
                .iter()
                .map(|d| MASK[at + d] as u16)
                .sum::<u16>()
                / 4;
            let start = ((y + 448 * (x / 256)) * 2048 + 1792 + x % 256) * 4;
            data[start..start + 4].copy_from_slice(&[255, 255, 255, alpha as u8]);
        }
    }
    for (y, line) in include_bytes!("../assets/belt.rgba")
        .chunks_exact(768 * 4)
        .enumerate()
    {
        let start = (y * 2048 + 1024) * 4;
        data[start..start + line.len()].copy_from_slice(line);
    }
    Atlas::from_rgba([2048, 1024], data)
}
struct Page<'a, 'b> {
    view: &'a mut ViewTick<'b>,
    scale: f32,
    i: u32,
}
impl Page<'_, '_> {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Ink, layer: i16) {
        if w <= 0. {
            return;
        }
        let p = Vec2::new(x, y) * self.scale;
        let d = Vec2::new(w, h) * self.scale;
        self.i += 1;
        self.view
            .instance(&format!("ui{}", self.i))
            .look(HudRect::new(p, d, c).layer(layer));
    }
    fn tile(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, c: Ink, layer: i16) {
        let (u, v, d) = if id >= 192 {
            ((id - 192) * 128, 768, 128)
        } else {
            (id % 16 * 64, id / 16 * 64, 64)
        };
        let (u, v, d) = if w.max(h) * self.scale * self.view.scale() < d as f32 * 0.68 {
            (1792 + (u / 2) % 256, v / 2 + 448 * (u / 512), d / 2)
        } else {
            (u, v, d)
        };
        let pos = Vec2::new(x, y) * self.scale;
        let size = Vec2::new(w, h) * self.scale;
        self.i += 1;
        self.view
            .instance(&format!("ui{}", self.i))
            .look(HudSprite::rect(u, v, d, d, pos, size).tint(c).layer(layer));
    }
    fn text(&mut self, text: &str, x: f32, y: f32, size: f32, c: Ink, center: bool, sans: bool) {
        let scale = size / 42.;
        let glyph = |b: u8| (b - 32) as usize + 96 * sans as usize;
        let width = |b| (MASK[glyph(b)] as f32 + if sans { 5.4 } else { 0.25 }) * scale;
        let mut left = x - if center {
            text.bytes().map(width).sum::<f32>() * 0.5
        } else {
            0.
        };
        for b in text.bytes() {
            if b != 32 {
                let x = left - 5. * scale;
                let y = y - 31. * scale;
                self.tile(
                    glyph(b) as u32,
                    x,
                    y + 1.4,
                    64. * scale,
                    64. * scale,
                    [4, 8, 13, c[3].min(210)],
                    5,
                );
                self.tile(glyph(b) as u32, x, y, 64. * scale, 64. * scale, c, 6);
            }
            left += width(b);
        }
    }
    fn diamond(&mut self, x: f32, y: f32, size: f32, ink: Ink, solid: bool) {
        self.tile(
            if solid { 193 } else { 194 },
            x - size * 0.5,
            y - size * 0.5,
            size,
            size,
            ink,
            4,
        )
    }
    fn shade(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.tile(192, x - w * 0.5, y - h * 0.5, w, h, DARK, 0)
    }
    fn art(&mut self, uv: [u32; 4], at: [f32; 2], factor: f32, c: Ink, layer: i16) {
        let [u, v, w, h] = uv;
        self.i += 1;
        self.view.instance(&format!("ui{}", self.i)).look(
            HudSprite::rect(
                1024 + u,
                v,
                w,
                h,
                Vec2::new(at[0], at[1]) * self.scale,
                Vec2::new(w as f32, h as f32) * (factor * self.scale),
            )
            .tint(c)
            .layer(layer),
        );
    }
}
const WHITE: Ink = [255; 4];
const SPELLS: [&str; 4] = ["Upwell", "Veil", "Sunburst", "Renewal"];
pub fn draw(s: &Walk, view: &mut ViewTick) {
    let q = &s.quest;
    if q.hidden {
        return;
    }
    let dims = view.size_points();
    let scale = (dims.width / 1024.).min(dims.height / 575.);
    let w = dims.width / scale;
    let h = dims.height / scale;
    let x = w * 0.5;
    let mut p = Page { view, scale, i: 0 };
    let zoom = 1.30;
    p.scale *= zoom;
    let left = x / zoom - 192.;
    let base = h / zoom - 104.;
    p.art([0, 0, 768, 208], [left, base], 0.5, WHITE, 1);
    for (i, t) in [q.life as f32 / MAX_LIFE as f32, q.mana / 100.]
        .into_iter()
        .enumerate()
    {
        let x = left + 33. + 254. * i as f32;
        let fill = (128. * t.clamp(0., 1.)).round() as u32;
        if fill > 0 {
            p.art(
                [128 * i as u32, 336 - fill, 128, fill],
                [x, base + 87. - fill as f32 * 0.5],
                0.5,
                WHITE,
                2,
            );
        }
        p.art([256, 208, 128, 128], [x, base + 23.], 0.5, WHITE, 3);
        let value = if i == 0 {
            format!("{}/{}", q.life, MAX_LIFE)
        } else {
            format!("{}", q.mana as u32)
        };
        p.text(&value, x + 32., base + 48., 12., IVORY, true, true);
    }
    for (slot, i) in [0, 2, 1, 3].into_iter().enumerate() {
        let at = left + 101. + 46. * slot as f32;
        let y = base + 33.;
        let selected = q.selected == i as u32 + 1
            || q.selected == 0
                && match i {
                    1 => q.shield > 0,
                    3 => q.heal > 0,
                    _ => q.action == Action::Draw && q.spell == i as u32 + 1,
                };
        let tint = if s.riding() || q.mana < COST[i] {
            [144, 143, 151, 255]
        } else {
            WHITE
        };
        p.art([i as u32 * 88, 336, 88, 88], [at, y], 0.5, tint, 2);
        if q.reuse[i] > 0 {
            let time = q.reuse[i] as f32;
            let height = 40. * time / DELAY[i] as f32;
            p.rect(at + 2., y + 42. - height, 40., height, [4, 5, 14, 205], 3);
            p.text(
                &format!("{:.1}", time / 60.),
                at + 22.,
                y + 13.,
                16.,
                IVORY,
                true,
                true,
            );
        }
        if selected {
            p.art([448, 336, 104, 128], [at - 4., base + 23.], 0.5, WHITE, 4);
        }
    }
    p.scale = scale;
    let base = base * zoom;
    let stamp = s.realm.banner;
    if stamp > 0 && !q.controls && !q.aimed {
        let age = 246 - stamp;
        let (id, caption, t, span) = if age < 94 {
            (s.realm.from, "L E A V I N G", age, 94)
        } else {
            (s.realm.region, "E N T E R I N G", age - 94, 152)
        };
        let alpha = (255.
            * crate::ward::ease(t as f32 / 21.)
            * crate::ward::ease((span - t) as f32 / 29.)) as u8;
        if alpha > 0 {
            let y = h * 0.119;
            p.art(
                [0, 464 + 120 * id, 768, 120],
                [x - 192., y],
                0.5,
                [255, 255, 255, alpha],
                2,
            );
            p.text(caption, x, y - 6., 11., [255, 226, 172, alpha], true, true);
        }
    }
    if q.aimed {
        let color = if s.aim_point().1 {
            [255, 132, 64, 255]
        } else {
            IVORY
        };
        let y = h * 0.5;
        for d in [-1., 1.] {
            for (thick, tint, layer) in [(3.5, DARK, 2), (1.6, color, 3)] {
                p.rect(x + d * 10. - 3., y - thick / 2., 6., thick, tint, layer);
                p.rect(x - thick / 2., y + d * 10. - 3., thick, 6., tint, layer);
            }
        }
        p.diamond(x, y, 5., color, true);
    }
    if q.fighting() && !q.controls {
        let mut count = 0;
        for h in &s.pack.hunters {
            if h.alive() && h.alert > 0 {
                count += 1;
            }
        }
        p.art([0, 888, 512, 132], [x - 128., 0.], 0.5, WHITE, 1);
        let name = if count == 1 {
            "Ashbound".to_string()
        } else {
            format!("Ashbound   x{count}")
        };
        p.text(&name, x, 14., 16., GOLD, true, false);

        p.rect(x - 74., 35., 148., 4., [37, 11, 15, 255], 2);
        let total = crate::hunt::health(s.pack.focus as usize) as f32;
        p.rect(
            x - 74.,
            35.,
            148. * q.seams as f32 / total,
            4.,
            [218, 50, 37, 255],
            3,
        );
    }
    let message = if q.aimed {
        format!(
            "{}     Left click to cast     Right click to cancel",
            SPELLS[q.selected.max(1) as usize - 1]
        )
    } else if s.can_mount() {
        "E   Mount Rowan".into()
    } else if q.retry > 0 {
        "You return to the last safe crossing".into()
    } else if q.miss > 0 {
        "Not ready".into()
    } else {
        String::new()
    };
    if !message.is_empty() && !q.controls {
        p.shade(x, base - 3., message.len() as f32 * 10. + 130., 43.);
        p.text(&message, x, base - 12., 15., IVORY, true, true);
    }
    if s.rowan.seat == crate::ride::SWING && !q.controls {
        p.shade(w - 60., h - 46., 164., 36.);
        p.text("E   Dismount", w - 60., h - 53., 13., IVORY, true, true);
    }
    p.text("H   Controls", w - 60., h - 31., 13., GOLD, true, true);
    if q.controls {
        let y = h * 0.5 - 178.;
        p.rect(x - 231., y, 462., 320., [18, 12, 16, 243], 1);
        p.rect(x - 230., y, 460., 1., GOLD, 2);
        p.rect(x - 230., y + 319., 460., 1., GOLD, 2);
        p.text("The Traveller", x, y + 21., 24., GOLD, true, false);
        for (i, (a, b)) in [
            ("W A S D", "Move     Shift to run     X to walk"),
            ("E", "Mount or dismount Rowan"),
            ("Left click", "Strike or cast the aimed spell"),
            ("Right click", "Cancel aim or raise the Veil"),
            ("Space", "Dodge"),
            ("1    Upwell", "Aim a bolt that staggers enemies"),
            ("2    Veil", "Repel attackers and block a blow"),
            ("3    Sunburst", "Aim an explosion at a group"),
            ("4    Renewal", "Recover three health"),
            ("P    V    H", "Hide HUD     Steady camera     Close help"),
        ]
        .into_iter()
        .enumerate()
        {
            let ty = y + 66. + i as f32 * 23.4;
            p.text(a, x - 205., ty, 13., GOLD, false, true);
            p.text(b, x - 75., ty, 12., IVORY, false, true);
        }
    }
}
