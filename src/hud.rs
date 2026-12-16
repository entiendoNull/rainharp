//! Glyph spacing and small-type coverage adapted from Rimewatch.
use crate::{quest::*, Walk};
use exact_game_2d::{Atlas, HudRect, HudSprite};
use exact_game_core::{math::Vec2, ViewTick};
type Ink = [u8; 4];
const IVORY: Ink = [255, 251, 231, 255];
const GOLD: Ink = [255, 218, 139, 255];
const BLUE: Ink = [143, 246, 255, 255];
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
                    [4, 8, 13, 210],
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
    fn ornament(&mut self, x: f32, y: f32) {
        for side in [-1., 1.] {
            for j in 0..18 {
                let u = j as f32;
                self.rect(
                    x + side * (8. + u * 4.) - 2.,
                    y - 0.42,
                    4.1,
                    0.84,
                    [251, 213, 136, (229. - u * 12.) as u8],
                    1,
                );
            }
            self.diamond(x + side * 25., y, 3., GOLD, true);
        }
        self.diamond(x, y, 10., GOLD, false);
        self.diamond(x, y, 4., IVORY, true);
    }
}
fn prompt(s: &Walk) -> (&'static str, &'static str) {
    let q = s.quest;
    let d = (s.objective() - s.position).length();
    if s.position.y > 0.15 {
        return if s.position.z < -41.0 {
            ("THE RAIN GARDEN", "The spring opens as you approach")
        } else if s.position.y > 11.45 {
            ("HARP HALL", "The twin falls")
        } else if s.position.x < 0. {
            ("THE HIGH WALK", "Harp Hall above    /    Terrace below")
        } else {
            ("THE HIGH WALK", "Harp Hall above    /    Silk Market below")
        };
    }
    if s.can_mount() {
        return ("ROWAN", "E    Mount");
    }
    if s.riding() {
        return (
            "ROWAN",
            "WASD    Ride      Shift    Gallop      E    Dismount",
        );
    }
    if q.retry > 0 {
        return (
            "THE COPPERWOOD",
            "Safe again. Return to the ruins when you're ready.",
        );
    }
    if q.aimed {
        return if !s.cast_range() {
            ("UPWELL", "Move a little closer")
        } else if q.fighting() && q.beat != Beat::Tired {
            ("UPWELL", "Wait for the Ashbound to tire")
        } else {
            ("UPWELL", "Left click to lift the water")
        };
    }
    match q.stage {
        Stage::Meet if d < 2.65 => ("THE MISSING NOTE", "E    Speak to the keeper"),
        Stage::Meet if s.position.x > 7. => (
            "THE MISSING NOTE",
            "Return to the keeper by the terrace fire",
        ),
        Stage::Meet => ("THE MISSING NOTE", "Find the keeper beside the fire"),
        Stage::Lesson if s.cast_range() => {
            ("THE SILENT LEAF", "Left click    Cast Upwell on the harp")
        }
        Stage::Lesson if q.age < 348 => (
            "THE KEEPER",
            "One voice has gone quiet. Lend the harp a little water.",
        ),
        Stage::Lesson => ("THE SILENT LEAF", "Approach the golden harp by the bridge"),
        Stage::Trail if q.age < 245 => (
            "THE KEEPER",
            "Hear it? Follow the dry channel to its source.",
        ),
        Stage::Trail if s.position.x < 8. => {
            ("THE MISSING NOTE", "Cross the root bridge beside the harp")
        }
        Stage::Trail if s.position.x > 156. => ("THE OLD CISTERN", "Enter the ruined circle"),
        Stage::Trail if s.position.x > 55. => {
            ("THE COPPERWOOD", "Follow the channel to the ruined spring")
        }
        Stage::Trail if s.position.x > 24. => (
            "THE SILK MARKET",
            "Find Rowan on the right or walk through the east gate",
        ),
        Stage::Trail => ("", ""),
        Stage::Fight => match q.beat {
            Beat::Rise => ("THE ASHBOUND", "A river spirit is trapped inside"),
            Beat::Paw | Beat::Rush | Beat::Coil | Beat::Sweep if q.shield > 0 || q.parry > 0 => {
                ("THE ASHBOUND", "The veil holds")
            }
            Beat::Paw | Beat::Rush => ("THE ASHBOUND", "Space    Sidestep the charge"),
            Beat::Coil | Beat::Sweep if q.recharge == 0 => (
                "THE ASHBOUND",
                "Right click    Shield     /     Space    Dodge",
            ),
            Beat::Coil | Beat::Sweep => ("THE ASHBOUND", "Space    Dodge the sweep"),
            Beat::Tired if !s.cast_range() => ("THE ASHBOUND TIRES", "Move closer to cast Upwell"),
            Beat::Tired => (
                "THE ASHBOUND TIRES",
                "Left click    Draw water from its shell",
            ),
            Beat::Open if d > REACH => ("THE SEAM IS OPEN", "Close the distance"),
            Beat::Open => ("THE SEAM IS OPEN", "Left click    Strike with Dawn"),
            Beat::Break => ("ONE SEAM REMAINS", "Wait for the next opening"),
            Beat::Leap => ("", ""),
        },
        Stage::Freed if q.released() => ("", ""),
        Stage::Freed if d < 3. => ("THE OLD CISTERN", "E    Open the sluice"),
        Stage::Freed => ("THE OLD CISTERN", "Approach the golden seal"),
        Stage::Return if q.flow < 155 => ("", ""),
        Stage::Return => ("FIRST WATER", "Follow the stream back to the harp"),
        Stage::Home if q.age < 360 => ("THE MISSING NOTE", "The rain harp sings again"),
        Stage::Home if (s.position - KEEPER).length() < 2.65 => {
            ("THE KEEPER", "E    Play the quest again")
        }
        Stage::Home => ("", ""),
    }
}
pub fn draw(s: &Walk, view: &mut ViewTick) {
    let q = s.quest;
    if q.hidden || s.portrait > 0.05 {
        return;
    }
    let dims = view.size_points();
    let scale = (dims.width / 1024.).min(dims.height / 575.);
    let w = dims.width / scale;
    let h = dims.height / scale;
    let x = w * 0.5;
    let mut p = Page { view, scale, i: 0 };
    if q.controls {
        p.shade(x, h * 0.5, 734., h * 1.41);
        p.ornament(x, h * 0.5 - 159.);
        p.text("Rainharp", x, h * 0.5 - 122., 32., IVORY, true, false);
        for (i, (a, b)) in [
            ("W A S D", "Move"),
            ("X   /   SHIFT", "Walk   /   Sprint"),
            ("MOUSE   /   ARROWS", "Look around"),
            ("E", "Speak, ride or interact"),
            ("LEFT CLICK", "Cast Upwell or strike"),
            ("RIGHT CLICK", "Raise the veil"),
            ("SPACE", "Dodge"),
            ("K   /   F   /   J", "Aim   /   Upwell   /   Strike"),
            ("C   /   P", "Portrait   /   Hide guidance"),
            ("V", "Toggle cinematic camera"),
            ("H", "Close controls"),
        ]
        .iter()
        .enumerate()
        {
            let y = h * 0.5 - 77. + i as f32 * 24.;
            p.text(a, x - 106., y, 10., GOLD, true, true);
            p.text(b, x - 1., y, 15., IVORY, false, false);
        }
        return;
    }
    if q.fighting() {
        p.shade(x, 33., 234., 108.);
        p.text("HEART", x - 40., 19., 8.5, IVORY, true, true);
        p.text("SEAMS", x + 40., 19., 8.5, IVORY, true, true);
        for i in 0..3 {
            p.diamond(
                x - 56. + i as f32 * 16.,
                37.,
                11.,
                if q.hurt > 40 {
                    [255, 116, 79, 255]
                } else {
                    GOLD
                },
                i < q.life,
            );
        }
        for i in 0..2 {
            p.diamond(x + 32. + i as f32 * 16., 37., 11., BLUE, i < q.seams)
        }
        p.rect(x, 15., 0.75, 28., [238, 226, 194, 109], 3);
    }
    let (a, b) = prompt(s);
    if b != "" {
        let y = h - 48.;
        let width = (b.len() as f32 * 12. + 250.).clamp(451., 900.);
        p.shade(x, y, width, 132.);
        p.shade(x, y, width * 0.83, 97.);
        p.text(
            a,
            x,
            y - 14.,
            10.,
            if matches!(q.beat, Beat::Tired | Beat::Open) {
                BLUE
            } else {
                GOLD
            },
            true,
            true,
        );
        p.text(b, x, y + 9., 17., IVORY, true, false);
        if q.fighting() && matches!(q.beat, Beat::Tired | Beat::Open) {
            let limit = if q.beat == Beat::Tired { 184. } else { 260. };
            let u = 1. - q.clock as f32 / limit;
            p.rect(x - 63. * u, y + 28., 126. * u, 1.43, BLUE, 3);
        } else {
            p.ornament(x, y + 30.)
        }
    }
    if q.stage == Stage::Meet && s.ticks < 500 {
        p.shade(97., h - 32., 313., 87.);
        p.text(
            "WASD   Move     H   Controls",
            21.,
            h - 29.,
            10.5,
            IVORY,
            false,
            true,
        )
    }
}
