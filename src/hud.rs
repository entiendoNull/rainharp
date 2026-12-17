//! Glyph spacing and small-type coverage adapted from Rimewatch.
use crate::{quest::*, Walk};
use exact_game_2d::{Atlas, HudRect, HudSprite};
use exact_game_core::{
    math::{cos, sin, Vec2, Vec3},
    ViewTick,
};
type Ink = [u8; 4];
const IVORY: Ink = [255, 251, 231, 255];
const GOLD: Ink = [255, 218, 139, 255];

const DARK: Ink = [6, 15, 23, 214];
const MASK: &[u8] = include_bytes!("../assets/letters.bin");
// The fourth title fits in the unused strip beneath the large spell icons.
fn belt_uv(u: u32, v: u32) -> (u32, u32) {
    if v >= 1024 {
        (u, 900 + v - 1024)
    } else {
        (u + 1024, v)
    }
}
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
        let (u, v) = belt_uv(0, y as u32);
        let start = (v as usize * 2048 + u as usize) * 4;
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
        let size = Vec2::new(uv[2] as f32, uv[3] as f32) * factor;
        self.art_size(uv, at, size, c, layer);
    }
    fn art_size(&mut self, uv: [u32; 4], at: [f32; 2], size: Vec2, c: Ink, layer: i16) {
        let [u, v, w, h] = uv;
        let (u, v) = belt_uv(u, v);
        self.i += 1;
        self.view.instance(&format!("ui{}", self.i)).look(
            HudSprite::rect(
                u,
                v,
                w,
                h,
                Vec2::new(at[0], at[1]) * self.scale,
                size * self.scale,
            )
            .tint(c)
            .layer(layer),
        );
    }
}
const WHITE: Ink = [255; 4];

fn meter(p: &mut Page, id: u32, x: f32, y: f32, fraction: f32) {
    let fraction = fraction.clamp(0., 1.);
    let (width, height) = if id == 0 { (186., 6.) } else { (236., 16.) };
    if fraction > 0. {
        p.art_size(
            [410 + id * 96, 303, 88, 16],
            [x, y],
            Vec2::new(width * fraction, height),
            WHITE,
            2,
        );
        if id == 0 {
            p.diamond(x + width * fraction, y + 3., 16., IVORY, true);
        }
    }
    if id == 1 {
        for k in 1..MAX_LIFE {
            p.rect(
                x + width * k as f32 / MAX_LIFE as f32 - 1.5,
                y,
                3.,
                height,
                [34, 10, 14, 240],
                3,
            );
        }
    }
}

// The split design is drawn on a 1920-wide canvas. Anchor each element to
// its own corner so the gap between the spell pairs absorbs wider views.
fn split(s: &Walk, p: &mut Page, w: f32, h: f32) {
    let q = &s.quest;
    let total = (0..crate::hunt::POSTS.len())
        .map(crate::hunt::reward)
        .sum::<u32>();
    p.art([0, 224, 352, 104], [16., 10.], 1., WHITE, 1);
    p.text(
        &format!("{} / {total}", s.pack.xp),
        250.,
        48.,
        24.,
        IVORY,
        true,
        true,
    );
    meter(p, 0, 121., 69., s.pack.xp as f32 / total as f32);
    let top = h - 276.;
    for i in 0..2 {
        let left = i == 0;
        let edge = if left { 0. } else { w - 444. };
        p.art([i * 384, 0, 378, 216], [edge, top], 1. / 0.85, WHITE, 1);
        let x = edge + if left { 94. } else { 108. };
        let (amount, limit) = if left {
            (q.life, MAX_LIFE)
        } else {
            (q.mana.round() as u32, 100)
        };
        p.text(
            &format!("{amount} / {limit}"),
            x + 178.,
            top + 46.,
            23.,
            IVORY,
            true,
            true,
        );
        meter(
            p,
            i + 1,
            x + 3.,
            top + 64.,
            if left {
                q.life as f32 / MAX_LIFE as f32
            } else {
                q.mana / 100.
            },
        );
    }
    for (slot, i) in BELT.into_iter().enumerate() {
        let cx = [260., 348., w - 348., w - 260.][slot];
        let cy = h - 100.;
        let casting = q.action == Action::Draw && q.spell == i as u32 + 1;
        let selected = q.selected == i as u32 + 1
            || q.selected == 0
                && match i {
                    1 => q.shield > 0,
                    3 => q.heal > 0,
                    _ => casting,
                };
        let unavailable = s.riding() || q.mana < COST[i] || i == 3 && q.life == MAX_LIFE;
        let tint = if unavailable && !selected {
            [140, 148, 158, 255]
        } else {
            WHITE
        };
        p.art(
            [i as u32 * 88, 336, 88, 88],
            [cx - 40., cy - 40.],
            80. / 88.,
            tint,
            2,
        );
        if q.reuse[i] > 0 {
            let time = q.reuse[i] as f32;
            let height = 72. * time / DELAY[i] as f32;
            p.rect(cx - 36., cy + 36. - height, 72., height, [1, 7, 17, 195], 3);
            p.rect(cx - 35., cy - 21., 70., 33., [2, 10, 15, 164], 3);
            p.text(
                &format!("{:.1}", (time / 6.).ceil() / 10.),
                cx,
                cy + 5.,
                26.,
                IVORY,
                true,
                true,
            );
        }
        if selected {
            p.art(
                [448, 336, 104, 128],
                [cx - 47.27, cy - 58.18],
                80. / 88.,
                WHITE,
                4,
            );
            if casting {
                p.rect(
                    cx - 35.,
                    cy - 34.,
                    70. * (q.frame as f32 / 22.).min(1.),
                    6.,
                    IVORY,
                    5,
                );
            }
        }
        // Keep the number plate above every dimmer and selection flare.
        p.art(
            [527 + slot as u32 * 59, 230, 56, 54],
            [cx - 28., cy + 19.],
            1.,
            WHITE,
            6,
        );
    }
}

fn prompts(s: &Walk, p: &mut Page, w: f32) {
    p.art([360, 231, 168, 67], [w - 201., 24.], 1., WHITE, 1);
    let prompt = if s.can_mount() {
        "E   Mount"
    } else if s.rowan.seat == crate::ride::SWING {
        "E   Dismount"
    } else {
        return;
    };
    p.shade(w - 117., 113., 223., 70.);
    p.text(prompt, w - 117., 121., 23., IVORY, true, true);
}

const SPELLS: [&str; 4] = ["Upwell", "Veil", "Sunburst", "Renewal"];
fn combat_feedback(s: &Walk, p: &mut Page, w: f32, h: f32) {
    let cam = s.camera().pose;
    let lens = s.field_of_view() * 0.5;
    let focal = h * 0.5 * cos(lens) / sin(lens);
    let project = |at: Vec3| {
        let v = cam.rotation.inverse().rotate(at - cam.translation);
        (v.z < -0.7).then(|| (w * 0.5 - v.x * focal / v.z, h * 0.5 + v.y * focal / v.z))
    };
    let mut placed: Vec<(f32, f32)> = Vec::new();
    if s.quest.aimed {
        let sight = s.quest.sight;
        if let Some(target) = s.pack.hunters.get(sight.hunter as usize) {
            if let Some((x, y)) = project(target.at + Vec3::Y * 2.95) {
                let y = (y - 10.).max(67.);
                p.diamond(x, y, 18., DARK, true);
                p.diamond(x, y, 15., GOLD, false);
                if sight.locked() || s.quest.pending > 0 {
                    p.diamond(x, y, 7., IVORY, true);
                }
                placed.push((x, y));
            }
        }
    }
    for n in &s.pack.notices {
        if n.amount == 0 || n.age >= 90 {
            continue;
        }
        let Some((x, mut y)) = project(n.at + Vec3::Y * 2.7) else {
            continue;
        };
        let t = n.age as f32;
        if x < 0. || x > w || y > h || y < -108. {
            continue;
        }
        let x = x.clamp(45., w - 45.);
        let top = if (x - w * 0.5).abs() < 110. { 75. } else { 37. };
        y = (y - top).max(46.) + top - 44. * crate::ward::ease(t / 79.);
        while placed
            .iter()
            .any(|&(u, v)| (x - u).abs() < 69. && (y - v).abs() < 41.)
        {
            y += 42.;
        }
        placed.push((x, y));
        let alpha = |end: f32| (255. * crate::ward::ease((end - t) / 25.)) as u8;
        if t < 61. {
            let mut ink = if n.amount > SLASH {
                [255, 182, 98, 255]
            } else {
                IVORY
            };
            ink[3] = alpha(61.);
            let size = if n.amount > SLASH { 26. } else { 21. };
            p.text(
                &n.amount.to_string(),
                x,
                y,
                size + 5. * crate::ward::ease(1. - t / 11.),
                ink,
                true,
                true,
            );
        }
        if n.xp > 0 && t >= 5. {
            let a = alpha(90.).min(((t - 5.) * 37.) as u8);
            let ink = [255, 215, 112, a];
            p.tile(192, x - 55., y + 5., 110., 34., [12, 8, 6, a], 4);
            p.text(&format!("+{} XP", n.xp), x, y + 22., 16., ink, true, true);
        }
    }
}
pub fn draw(s: &Walk, view: &mut ViewTick) {
    let q = &s.quest;
    let dims = view.size_points();
    let scale = (dims.width / 1024.).min(dims.height / 575.);
    let w = dims.width / scale;
    let h = dims.height / scale;
    let x = w * 0.5;
    let mut p = Page { view, scale, i: 0 };
    let factor = 1024. / 1920.;
    p.scale = scale * factor;
    split(s, &mut p, w / factor, h / factor);
    if !q.hidden && !q.controls {
        prompts(s, &mut p, w / factor);
    }
    p.scale = scale;
    let base = h - 104.;
    if !q.controls {
        combat_feedback(s, &mut p, w, h);
    }
    let stamp = s.realm.banner;
    if stamp > 0 && !q.hidden && !q.controls && !q.aimed {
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
                [0, if id == 3 { 1024 } else { 464 + 120 * id }, 768, 120],
                [x - 192., y],
                0.5,
                [255, 255, 255, alpha],
                2,
            );
            let caption = if id == 3 {
                if age < 94 {
                    "LEAVING THE SUNKEN KINGDOM OF"
                } else {
                    "ENTERING THE SUNKEN KINGDOM OF"
                }
            } else {
                caption
            };
            p.text(caption, x, y - 6., 11., [255, 226, 172, alpha], true, true);
        }
    }
    if q.aimed {
        let aim = q.sight;
        let color = if aim.short > 0. {
            p.shade(x, h * 0.5 + 35., 258., 41.);
            p.text(
                &format!("Out of range   +{:.1} m", aim.short.max(0.1)),
                x,
                h * 0.5 + 39.,
                14.,
                [255, 199, 147, 255],
                true,
                true,
            );
            [252, 90, 64, 255]
        } else if aim.locked() {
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
        let name = if crate::hunt::lizard(s.pack.focus as usize) {
            if count == 1 {
                "Lizardman".into()
            } else {
                format!("Lizardmen   x{count}")
            }
        } else if count == 1 {
            "Ashbound".to_string()
        } else {
            format!("Ashbound   x{count}")
        };
        p.text(&name, x, 14., 16., GOLD, true, false);

        p.rect(x - 74., 35., 148., 4., [37, 11, 15, 255], 2);
        let hp = crate::hunt::health(s.pack.focus as usize);
        p.text(
            &format!("{} / {}", q.seams, hp),
            x,
            49.,
            13.,
            IVORY,
            true,
            true,
        );
        let total = hp as f32;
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
        let hint = if q.pending > 0 && q.sight.short > 0. {
            "Keep moving to cast"
        } else if q.pending > 0 {
            "Cast queued"
        } else {
            "Left click to cast"
        };
        let spell = SPELLS[q.selected.max(1) as usize - 1];
        if !q.hidden {
            format!("{spell}     {hint}     Right click to cancel")
        } else if q.pending > 0 {
            format!("{spell}     {hint}")
        } else {
            String::new()
        }
    } else if q.retry > 0 {
        "You return to the last safe crossing".into()
    } else if q.miss > 0 {
        "Not ready".into()
    } else if !q.hidden && s.realm.chime > 0 {
        if s.realm.bells == 7 {
            "Three jade bells ring. Mana returns faster.".into()
        } else {
            format!("Jade bells    {} / 3", s.realm.bells.count_ones())
        }
    } else if !q.hidden
        && (794. ..818.).contains(&s.position.x)
        && s.realm.bells == 0
        && !q.fighting()
        && s.realm.banner == 0
    {
        "Ring the jade bells in the hall, watchtower and temple".into()
    } else {
        String::new()
    };
    if !message.is_empty() && !q.controls {
        p.shade(x, base - 3., message.len() as f32 * 10. + 130., 43.);
        p.text(&message, x, base - 12., 15., IVORY, true, true);
    }
    if q.controls {
        let y = h * 0.5 - 178.;
        p.rect(x - 231., y, 462., 320., [18, 12, 16, 243], 1);
        p.rect(x - 230., y, 460., 1., GOLD, 2);
        p.rect(x - 230., y + 319., 460., 1., GOLD, 2);
        p.text("The Traveller", x, y + 21., 24., GOLD, true, false);
        for (i, (a, b)) in [
            ("W A S D", "Move     Shift to run     X to walk"),
            ("E", "Mount or dismount"),
            ("Left click", "Strike or cast the aimed spell"),
            ("Right click", "Cancel aim or raise the Veil"),
            ("Space", "Dodge"),
            ("1    Veil", "Repel attackers and block a blow"),
            ("2    Renewal", "Recover up to three health"),
            ("3    Upwell", "Stagger a target within 20 m"),
            ("4    Sunburst", "Blast a group within 15 m"),
        ]
        .into_iter()
        .enumerate()
        {
            let ty = y + 66. + i as f32 * 23.4;
            p.text(a, x - 205., ty, 13., GOLD, false, true);
            p.text(b, x - 75., ty, 12., IVORY, false, true);
        }
        p.rect(x - 205., y + 267., 410., 1., [138, 106, 65, 190], 2);
        for (offset, key, label) in [
            (-205., "P", "Toggle hints"),
            (-75., "V", "Steady camera"),
            (94., "H", "Close help"),
        ] {
            p.text(key, x + offset, y + 293., 13., GOLD, false, true);
            p.text(label, x + offset + 20., y + 293., 12., IVORY, false, true);
        }
    }
}
