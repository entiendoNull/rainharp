#![forbid(unsafe_code)]
use exact_game_core::math::{atan2, cos, sin, Pose, Quat, Vec3};
use exact_game_core::*;
use exact_game_web::{Capabilities, Renderer, WebGame};
mod scene;
pub mod sound;
pub mod traveller;
pub const IDENTITY: Identity = Identity {
    logic: 0x71f7_d40a_ab90_181d,
    content: 0,
};
pub const SEED: u64 = 62;
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Args {
    pub paused: bool,
    pub walk_test: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Walk {
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub heading: f32,
    pub stride: f32,
    pub ticks: u32,
    pub ripple: Vec3,
    pub ripple_age: u32,
    pub arm_length: f32,
}
pub struct TheGame;
components! {resources:[Walk]}
fn forward(yaw: f32) -> Vec3 {
    Vec3::new(sin(yaw), 0., -cos(yaw))
}
fn right(yaw: f32) -> Vec3 {
    Vec3::new(cos(yaw), 0., sin(yaw))
}
impl Walk {
    fn advance(&mut self, input: &Input, walk_test: bool) {
        self.ticks = self.ticks.wrapping_add(1);
        self.ripple_age = self.ripple_age.saturating_add(1);
        let p = input.player(Player(0));
        let held = |name| p.held(name) as u8 as f32;
        let [x, y] = p.axis("look");
        self.yaw += x + 0.035 * (held("east") - held("west"));
        self.pitch = (self.pitch - y + 0.022 * (held("up") - held("down"))).clamp(-0.88, 0.68);
        let mut wish = forward(self.yaw) * (held("forward") - held("back"))
            + right(self.yaw) * (held("right") - held("left"));
        let mut speed = if p.held("walk") {
            1.6
        } else if p.held("sprint") {
            7.
        } else {
            4.6
        };
        if walk_test {
            // Repeat the same walk and return with the live simulation and camera.
            let half = self.ticks % 900;
            let tick = half % 450;
            let pan = ((tick as f32 - 260.) / 172.).clamp(0., 1.);
            self.yaw = std::f32::consts::PI * ((half / 450) as f32 + pan * pan * (3. - 2. * pan));
            self.pitch = -0.15 * (1. - cos(std::f32::consts::TAU * self.ticks as f32 / 450.)) * 0.5;
            wish = if (12..252).contains(&tick) {
                forward(self.yaw)
            } else {
                Vec3::ZERO
            };
            speed = 1.6;
        }
        self.velocity += (wish.normalize_or_zero() * speed - self.velocity) * 0.26;
        let prev = self.position;
        let mut next = prev + self.velocity * (1. / 60.);
        let centre = Vec3::new(-2., 0., -1.);
        let delta = next - centre;
        if delta.length() > 7.6 {
            let normal = delta.normalize_or_zero();
            let tangent = self.velocity - normal * self.velocity.dot(normal);
            if tangent.length() < 0.34 * self.velocity.length() {
                next = prev;
            } else {
                next = centre + normal * 7.6;
            }
        }
        for (x, z, r) in [
            (-2.55, -3.35, 1.02),
            (4.37, -3.38, 1.08),
            (-7.2, -1., 3.2),
            (8., 5., 2.8),
            (-4., -1., 1.02),
            (-4.3, -4., 1.1),
            (3.75, -4., 1.05),
            (4., 2., 1.12),
            (-2.9, 4., 1.16),
        ] {
            let base = Vec3::new(x, 0., z);
            if (next - base).length() < r {
                next = base + (next - base).normalize_or_zero() * r;
            }
        }
        self.velocity = (next - prev) * 60.;
        self.position = next;
        let moved = (next - prev).length();
        if moved > 0.0001 {
            let diff = atan2(self.velocity.x, -self.velocity.z) - self.heading;
            self.heading += atan2(sin(diff), cos(diff)).clamp(-0.27, 0.27);
            let step = traveller::stride(moved * 60.);
            self.stride = (self.stride + moved / step) % 1.;
        }
        self.arm_length = self.camera_arm().4.min(self.arm_length + 0.036);
    }
    fn camera_arm(&self) -> (Vec3, Vec3, Vec3, Vec3, f32) {
        let pitch = self.pitch - 0.05236;
        let line = forward(self.yaw) * cos(pitch) + Vec3::Y * sin(pitch);
        let side = right(self.yaw);
        let pivot = self.position + Vec3::Y * 1.95;
        let arm = side * 0.8 - line * 4.5;
        let mut len = 1f32;
        let h = Vec3::new(arm.x, 0., arm.z);
        let distance = h.length();
        for (x, z, radius, height) in [
            (-7.2, -1., 3.3, 18.),
            (8., 5., 2.8, 18.),
            (-2.55, -3.35, 0.96, 1.5),
            (4.37, -3.38, 1.05, 3.9),
        ] {
            let origin = self.position - Vec3::new(x, 0., z);
            let along = -origin.dot(h) / distance;
            let nearest = along.clamp(0., distance);
            let gap = (origin + h * (nearest / distance)).length() - radius;
            // Keep the near plane clear. Soften the approach to a tangent before
            // the line intersects, and let the camera pass above the kiln.
            let lowest = pivot.y + arm.y.min(0.) * ((along + radius) / distance).clamp(0., 1.);
            let clearance = gap.max(4. * (lowest - height));
            if clearance >= 1.2 || along <= 0. {
                continue;
            }
            let inset = (radius * radius - (gap + radius) * (gap + radius))
                .max(0.)
                .sqrt();
            let contact = ((nearest - inset.max(0.35)) / distance).clamp(0.13, 1.);
            let u = (clearance / 1.2).clamp(0., 1.);
            len = len.min(contact + (1. - contact) * u * u * (3. - 2. * u));
        }
        (pivot, arm, side, line, len)
    }
    pub fn camera(&self) -> Camera {
        let (pivot, arm, side, line, limit) = self.camera_arm();
        let len = self.arm_length.min(limit);
        let mut eye = pivot + arm * len;
        eye.y = eye.y.max(0.45) + 0.4 * (1. - len);
        Camera::new(
            Pose {
                translation: eye,
                rotation: Quat::from_columns(side, side.cross(line), -line),
                ..Pose::IDENTITY
            },
            Lens::perspective(0.96, 0.07),
        )
    }
}
impl Game for TheGame {
    type Args = Args;
    fn registration() -> Registration {
        Registration::new()
            .hz(60)
            .pause("paused")
            .list(list())
            .list(exact_game_render_core::list())
            .list(exact_game_3d::list())
            .list(exact_game_3d::effects_list())
            .list(exact_game_3d::lamp_list())
            .list(exact_game_3d::local_shadow_list())
            .list(exact_game_post::list())
            .list(exact_game_post::grade_list())
            .list(exact_game_post::tone_map_list())
            .list(exact_game_post::ao_list())
            .list(exact_game_post::contact_shadows_list())
            .list(exact_game_post::bloom_list())
            .list(scene::list())
            .list(exact_game_audio::list())
    }
    fn setup(w: &mut World, _: &Args) {
        w.insert_resource(Walk {
            arm_length: 1.,
            ripple_age: 120,
            ..Walk::default()
        });
    }
    fn tick(w: &mut World, input: &Input, args: &Args) {
        let mut step = None;
        let ticks;
        {
            let mut s = w.resource_mut::<Walk>();
            let before = s.stride;
            s.advance(input, args.walk_test);
            ticks = s.ticks;
            if (before < 0.5 && s.stride >= 0.5) || before > s.stride {
                let bone = if s.stride < 0.5 { "bootR" } else { "bootL" };
                let mut boot = traveller::pose(&s, bone).translation;
                boot.y = 0.;
                let radius = (boot - Vec3::new(-2., 0., -1.)).length();
                let wet = (3.38..3.93).contains(&radius);
                if wet {
                    s.ripple = boot;
                    s.ripple_age = 0;
                }
                step = Some(if wet { "splash" } else { "sole" });
            }
        }
        if let Some(name) = step {
            sound::cue(w, name, 0.22, 0.9 + (ticks % 7) as f32 * 0.031);
        }
        match ticks % 660 {
            39 => sound::cue(w, "bronze", 0.16, 1.),
            100 => sound::cue(w, "bronze", 0.14, 1.498),
            _ => {}
        }
    }
    fn present(read: &Read, p: &mut Present, _: &Settings) {
        p.global(scene::place);
        p.global(|out| {
            let s = read.resource::<Walk>();
            scene::moving(out, &s);
            sound::ambience(&s, out);
        });
    }
    fn view(read: &Read, view: &mut ViewTick) {
        let s = read.resource::<Walk>();
        view.camera(s.camera());
        scene::grade(view, &s);
    }
}
impl WebGame for TheGame {
    fn renderer(c: Capabilities, g: u32, l: u64) -> Renderer {
        Renderer::for_post(c, g, l)
    }
    fn producers(r: &mut Renderer) {
        scene::register(r);
    }
    fn identity() -> Identity {
        IDENTITY
    }
}
#[cfg(target_arch = "wasm32")]
exact_game_web::export!(TheGame);
#[cfg(not(target_arch = "wasm32"))]
pub fn bindings() -> exact_game_native::Bindings {
    let mut b = exact_game_native::Bindings::new();
    for (a, k) in [
        ("forward", "KeyW"),
        ("back", "KeyS"),
        ("left", "KeyA"),
        ("right", "KeyD"),
        ("walk", "KeyX"),
        ("sprint", "ShiftLeft"),
        ("east", "ArrowRight"),
        ("west", "ArrowLeft"),
        ("up", "ArrowUp"),
        ("down", "ArrowDown"),
    ] {
        b.bind_action(Player(0), a, k).unwrap();
    }
    b.bind_axis(
        Player(0),
        "look",
        "PointerMotion",
        exact_game_input::AxisConfig::new(0., 0.0035).unwrap(),
    )
    .unwrap();
    b
}
