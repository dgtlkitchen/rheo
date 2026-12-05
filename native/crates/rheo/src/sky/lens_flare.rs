//! `RheoLensFlare`: every value of the sun's lens flare (WI-133, WX-40), and the parameter block
//! its kernel reads. The flare is drawn by `RheoLensFlareEffect` (`lens_flare/effect.rs`) with
//! `addons/rheo/shaders/compute/lens_flare.glsl`. Lengths are in screen heights.
#![expect(
    missing_docs,
    reason = "gdext generates undocumented accessors for #[export] fields"
)]

use godot::builtin::{Color, Vector3};
use godot::classes::{IResource, Resource};
use godot::obj::Base;
use godot::prelude::{GodotClass, godot_api};

use super::effect::Camera;

pub mod effect;
pub mod occlusion;

/// The look of the sun's lens flare. Set it on `RheoSky.lens_flare`; leave it empty, or turn
/// `enabled` off, for no flare (the Low tier, WX-39).
#[derive(GodotClass)]
#[class(tool, init, base = Resource)]
pub struct RheoLensFlare {
    /// Draws the flare.
    #[export]
    #[init(val = true)]
    enabled: bool,
    /// The whole flare's brightness.
    #[export(range = (0.0, 8.0))]
    #[init(val = 1.0)]
    intensity: f32,
    /// The whole flare's tint, on top of the sunlight's colour.
    #[export]
    #[init(val = Color::WHITE)]
    tint: Color,
    /// Seeds the ghosts' places, sizes and tints and the starburst's spoke lengths.
    #[export(range = (0.0, 65535.0))]
    #[init(val = 7)]
    seed: i32,

    /// The bright core around the sun.
    #[export_group(name = "Glare", prefix = "glare_")]
    #[export(range = (0.0, 4.0))]
    #[init(val = 0.5)]
    glare_intensity: f32,
    /// The core's radius.
    #[export(range = (0.001, 0.5))]
    #[init(val = 0.05)]
    glare_size: f32,
    /// A wide, faint falloff around the core.
    #[export(range = (0.0, 2.0))]
    #[init(val = 0.2)]
    glare_wide: f32,

    /// Spokes from the aperture's blades, with fine diffraction rays between them.
    #[export_group(name = "Starburst", prefix = "starburst_")]
    #[export(range = (0.0, 4.0))]
    #[init(val = 0.35)]
    starburst_intensity: f32,
    /// Spokes around the sun: twice the blades for an even blade count.
    #[export(range = (2.0, 32.0))]
    #[init(val = 12)]
    starburst_spokes: i32,
    /// How far the spokes reach.
    #[export(range = (0.01, 2.0))]
    #[init(val = 0.3)]
    starburst_length: f32,
    /// How thin the spokes are.
    #[export(range = (1.0, 400.0))]
    #[init(val = 40.0)]
    starburst_sharpness: f32,
    /// The spokes' turn, degrees.
    #[export(range = (0.0, 360.0))]
    starburst_rotation: f32,
    /// How much the spokes' lengths differ, `0..=1`.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.5)]
    starburst_jitter: f32,
    /// The fine diffraction rays between the spokes.
    #[export(range = (0.0, 2.0))]
    #[init(val = 0.6)]
    starburst_fine: f32,

    /// A thin horizontal streak through the sun.
    #[export_group(name = "Streak", prefix = "streak_")]
    #[export(range = (0.0, 4.0))]
    #[init(val = 0.12)]
    streak_intensity: f32,
    /// How far the streak reaches to each side.
    #[export(range = (0.01, 3.0))]
    #[init(val = 0.8)]
    streak_length: f32,
    /// The streak's thickness.
    #[export(range = (0.0005, 0.1))]
    #[init(val = 0.004)]
    streak_thickness: f32,
    /// The streak's tint.
    #[export]
    #[init(val = Color::from_rgb(0.55, 0.75, 1.0))]
    streak_tint: Color,

    /// Images of the aperture along the line from the sun through the screen centre.
    #[export_group(name = "Ghosts", prefix = "ghost_")]
    #[export(range = (0.0, 4.0))]
    #[init(val = 0.4)]
    ghost_intensity: f32,
    /// How many ghosts.
    #[export(range = (0.0, 12.0))]
    #[init(val = 6)]
    ghost_count: i32,
    /// How far apart the ghosts are along the line.
    #[export(range = (0.0, 1.5))]
    #[init(val = 0.35)]
    ghost_spacing: f32,
    /// The ghosts' typical radius.
    #[export(range = (0.005, 0.5))]
    #[init(val = 0.05)]
    ghost_size: f32,
    /// The aperture's blades: 0 for round ghosts.
    #[export(range = (0.0, 12.0))]
    #[init(val = 6)]
    ghost_blades: i32,
    /// How soft the ghosts' edges are.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.25)]
    ghost_softness: f32,
    /// The coloured fringe at the ghosts' edges.
    #[export(range = (0.0, 0.3))]
    #[init(val = 0.03)]
    ghost_chroma: f32,
    /// How much of a ghost's light sits in its rim, `0..=1`.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.35)]
    ghost_rim: f32,

    /// A ring around the screen centre, brightest on the sun's side.
    #[export_group(name = "Halo", prefix = "halo_")]
    #[export(range = (0.0, 4.0))]
    #[init(val = 0.08)]
    halo_intensity: f32,
    /// The ring's radius.
    #[export(range = (0.05, 1.5))]
    #[init(val = 0.42)]
    halo_radius: f32,
    /// The ring's width.
    #[export(range = (0.001, 0.3))]
    #[init(val = 0.02)]
    halo_width: f32,
    /// The ring's coloured spread.
    #[export(range = (0.0, 0.3))]
    #[init(val = 0.04)]
    halo_chroma: f32,

    /// Smudges and specks on the lens, lit only near the sun.
    #[export_group(name = "Dirt", prefix = "dirt_")]
    #[export(range = (0.0, 4.0))]
    #[init(val = 0.15)]
    dirt_intensity: f32,
    /// The size of the dirt pattern: larger values make finer smudges.
    #[export(range = (0.1, 8.0))]
    #[init(val = 1.0)]
    dirt_scale: f32,
    /// How many fine specks.
    #[export(range = (0.0, 2.0))]
    #[init(val = 0.5)]
    dirt_specks: f32,

    /// Where the flare starts to fade as the sun nears the screen's edge (0 centre, 1 edge).
    #[export_group(name = "Edges", prefix = "edge_")]
    #[export(range = (0.0, 2.0))]
    #[init(val = 0.9)]
    edge_fade_start: f32,
    /// Where it is gone.
    #[export(range = (0.0, 3.0))]
    #[init(val = 1.3)]
    edge_fade_end: f32,

    /// The open share of the sun's disc where the flare starts: below it, a sliver of sun peeking
    /// past an edge gives no flare at all.
    #[export_group(name = "Occlusion", prefix = "occlusion_")]
    #[export(range = (0.0, 0.5))]
    #[init(val = 0.05)]
    occlusion_threshold: f32,
    /// How the glare answers the open share: 1 in step with the light, higher values fade it
    /// faster as the sun hides.
    #[export(range = (0.25, 8.0))]
    #[init(val = 1.0)]
    occlusion_glare_power: f32,
    /// The same for the starburst, the streak and the lens dirt.
    #[export(range = (0.25, 8.0))]
    #[init(val = 1.75)]
    occlusion_starburst_power: f32,
    /// The same for the ghosts and the halo, which fade first.
    #[export(range = (0.25, 8.0))]
    #[init(val = 3.0)]
    occlusion_ghost_power: f32,
    /// How much the glare and the spokes shrink as the sun hides, `0..=1`.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.5)]
    occlusion_shrink: f32,
    /// How far the flare moves onto the open part of the disc, `0..=1`: 1 flares from what
    /// shows, 0 from the disc's centre even behind a wall.
    #[export(range = (0.0, 1.0))]
    #[init(val = 1.0)]
    occlusion_follow: f32,
    /// Seconds the flare takes to follow a change in what is open (about two thirds of it), so
    /// thin things passing the sun do not make it flicker. 0 for no easing. The editor never
    /// eases.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.08)]
    occlusion_smoothing: f32,

    base: Base<Resource>,
}

#[godot_api]
impl IResource for RheoLensFlare {}

/// A small integer as a float, clamped to `0..=max`.
fn small(x: i32, max: u16) -> f32 {
    f32::from(u16::try_from(x.clamp(0, i32::from(max))).unwrap_or(0))
}

impl RheoLensFlare {
    /// The flare's values now, or `None` when it is off. Main thread.
    #[must_use]
    pub fn settings(&self) -> Option<FlareSettings> {
        if !self.enabled || self.intensity <= 0.0 {
            return None;
        }
        Some(FlareSettings {
            intensity: self.intensity,
            tint: self.tint,
            seed: small(self.seed, u16::MAX),
            glare: [self.glare_intensity, self.glare_size, self.glare_wide],
            burst: [
                self.starburst_intensity,
                small(self.starburst_spokes, 64).max(2.0),
                self.starburst_length,
                self.starburst_sharpness,
            ],
            burst2: [
                self.starburst_rotation.to_radians(),
                self.starburst_jitter,
                self.starburst_fine,
            ],
            streak: [
                self.streak_intensity,
                self.streak_length,
                self.streak_thickness,
            ],
            streak_tint: self.streak_tint,
            ghosts: [
                self.ghost_intensity,
                small(self.ghost_count, 12),
                self.ghost_spacing,
                self.ghost_size,
            ],
            ghosts2: [
                small(self.ghost_blades, 12),
                self.ghost_softness,
                self.ghost_chroma,
                self.ghost_rim,
            ],
            halo: [
                self.halo_intensity,
                self.halo_radius,
                self.halo_width,
                self.halo_chroma,
            ],
            dirt: [self.dirt_intensity, self.dirt_scale, self.dirt_specks],
            edge: [self.edge_fade_start, self.edge_fade_end],
            occlusion: [
                self.occlusion_threshold,
                self.occlusion_glare_power,
                self.occlusion_starburst_power,
                self.occlusion_ghost_power,
            ],
            occlusion2: [
                self.occlusion_shrink,
                self.occlusion_follow,
                self.occlusion_smoothing,
            ],
        })
    }
}

/// A copy of a `RheoLensFlare`'s values that the render thread may read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlareSettings {
    pub intensity: f32,
    pub tint: Color,
    pub seed: f32,
    pub glare: [f32; 3],
    pub burst: [f32; 4],
    pub burst2: [f32; 3],
    pub streak: [f32; 3],
    pub streak_tint: Color,
    pub ghosts: [f32; 4],
    pub ghosts2: [f32; 4],
    pub halo: [f32; 4],
    pub dirt: [f32; 3],
    pub edge: [f32; 2],
    /// The open share where the flare starts, and the glare's, starburst's and ghosts' powers.
    pub occlusion: [f32; 4],
    /// Shrink, follow, and the easing's seconds.
    pub occlusion2: [f32; 3],
}

/// The sun the flare belongs to, from the current sky step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlareSun {
    /// Towards the sun.
    pub direction: Vector3,
    /// The sunlight after the air, linear, times its energy.
    pub color: Vector3,
    /// How far the sun is up: 0 below the horizon, 1 a few degrees above it.
    pub up: f32,
    /// The sun disc's angular radius, radians.
    pub radius: f32,
}

/// What one frame of the flare needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlareFrame {
    pub sun: FlareSun,
    pub settings: FlareSettings,
    /// The frame's step, seconds, for the visibility's easing.
    pub dt: f32,
    /// The frame's number (process frames), to tell a view drawn every frame from one that was
    /// not drawn for a while.
    pub tick: u64,
}

/// One view's place in the kernel's `Visible` buffer and its easing step this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewEase {
    pub slot: usize,
    pub step: f32,
}

/// Floats in the kernel's parameter block: fourteen `vec4`s.
pub const FLARE_FLOATS: usize = 56;

/// The sun's place on screen (uv), its disc radius in screen heights, and whether it is ahead of
/// the camera.
#[must_use]
pub fn sun_on_screen(sun: &FlareSun, cam: &Camera) -> [f32; 4] {
    let basis = cam.transform.basis;
    let (right, up, forward) = (basis.col_a(), basis.col_b(), -basis.col_c());
    let p = cam.projection.cols;
    // Godot's render projection flips y (a negative `p[1].y`); the image's rows run top-down
    // either way, so only the scale's size matters.
    let tan_x = if p[0].x == 0.0 {
        1.0
    } else {
        1.0 / p[0].x.abs()
    };
    let tan_y = if p[1].y == 0.0 {
        1.0
    } else {
        1.0 / p[1].y.abs()
    };
    let ahead = sun.direction.dot(forward);
    if ahead <= 0.01 {
        return [0.0; 4];
    }
    let ndc_x = sun.direction.dot(right) / (ahead * tan_x);
    let ndc_y = sun.direction.dot(up) / (ahead * tan_y);
    let radius = sun.radius.tan() / tan_y * 0.5;
    [ndc_x * 0.5 + 0.5, 0.5 - ndc_y * 0.5, radius, 1.0]
}

/// Whether the flare can show at all: the sun ahead of the camera, inside the edge where the
/// flare has faded out, and lit. When not, the pass dispatches nothing.
#[must_use]
pub fn may_show(frame: &FlareFrame, cam: &Camera) -> bool {
    let s = sun_on_screen(&frame.sun, cam);
    let edge = (s[0] * 2.0 - 1.0).abs().max((s[1] * 2.0 - 1.0).abs());
    let end = frame.settings.edge[1].max(frame.settings.edge[0] + 0.01);
    s[3] > 0.0 && edge < end && frame.sun.up * frame.settings.intensity > 0.0
}

/// The kernel's parameter block (`Params` in `lens_flare.glsl`), little-endian `std430`.
#[must_use]
pub fn params_bytes(frame: &FlareFrame, cam: &Camera, ease: ViewEase) -> Vec<u8> {
    let s = &frame.settings;
    let w = f32::from(cam.size[0]);
    let h = f32::from(cam.size[1]).max(1.0);
    let gain = s.intensity * frame.sun.up;
    let light = frame.sun.color * gain;
    let o = s.occlusion2;
    let blocks: [[f32; 4]; 14] = [
        sun_on_screen(&frame.sun, cam),
        [
            light.x * s.tint.r,
            light.y * s.tint.g,
            light.z * s.tint.b,
            w / h,
        ],
        [s.glare[0], s.glare[1], s.glare[2], s.edge[0]],
        s.burst,
        [s.burst2[0], s.burst2[1], s.burst2[2], s.seed],
        [s.streak[0], s.streak[1], s.streak[2], 0.0],
        [s.streak_tint.r, s.streak_tint.g, s.streak_tint.b, 0.0],
        s.ghosts,
        s.ghosts2,
        s.halo,
        [s.dirt[0], s.dirt[1], s.dirt[2], 0.0],
        [w, h, s.edge[1].max(s.edge[0] + 0.01), 0.0],
        s.occlusion,
        [o[0], o[1], ease.step, occlusion::slot_float(ease.slot)],
    ];
    let mut bytes = Vec::with_capacity(FLARE_FLOATS * 4);
    for x in blocks.iter().flatten() {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use godot::builtin::{Basis, Color, Projection, Transform3D, Vector3};

    use super::{
        FLARE_FLOATS, FlareFrame, FlareSettings, FlareSun, ViewEase, params_bytes, sun_on_screen,
    };
    use crate::sky::effect::Camera;

    fn camera() -> Camera {
        Camera {
            transform: Transform3D::new(Basis::IDENTITY, Vector3::ZERO),
            projection: Projection::create_perspective(90.0, 2.0, 0.1, 100.0, false),
            size: [200, 100],
        }
    }

    fn sun(direction: Vector3) -> FlareSun {
        FlareSun {
            direction,
            color: Vector3::ONE,
            up: 1.0,
            radius: 0.02,
        }
    }

    #[test]
    fn a_sun_straight_ahead_sits_in_the_middle() {
        let s = sun_on_screen(&sun(Vector3::new(0.0, 0.0, -1.0)), &camera());
        assert!((s[0] - 0.5).abs() < 1e-5 && (s[1] - 0.5).abs() < 1e-5);
        assert!(s[2] > 0.0 && (s[3] - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_sun_up_and_right_sits_up_and_right() {
        let s = sun_on_screen(&sun(Vector3::new(0.3, 0.3, -1.0).normalized()), &camera());
        assert!(s[0] > 0.5, "x {}", s[0]);
        assert!(s[1] < 0.5, "y {}", s[1]);
    }

    /// The render thread's projection has a negative y scale; the sun must still sit up.
    #[test]
    fn a_flipped_projection_keeps_the_sun_up() {
        let mut cam = camera();
        cam.projection.cols[1].y = -cam.projection.cols[1].y;
        let s = sun_on_screen(&sun(Vector3::new(0.3, 0.3, -1.0).normalized()), &cam);
        assert!(s[1] < 0.5, "y {}", s[1]);
        assert!(s[2] > 0.0, "radius {}", s[2]);
    }

    #[test]
    fn a_sun_behind_draws_nothing() {
        let s = sun_on_screen(&sun(Vector3::new(0.0, 0.0, 1.0)), &camera());
        assert_eq!(s, [0.0; 4]);
    }

    #[test]
    fn the_block_has_the_kernel_layout() {
        let settings = FlareSettings {
            intensity: 2.0,
            tint: Color::WHITE,
            seed: 7.0,
            glare: [0.5, 0.05, 0.2],
            burst: [0.3, 12.0, 0.35, 60.0],
            burst2: [0.0, 0.5, 0.6],
            streak: [0.1, 0.8, 0.004],
            streak_tint: Color::WHITE,
            ghosts: [0.1, 6.0, 0.35, 0.05],
            ghosts2: [6.0, 0.25, 0.03, 0.35],
            halo: [0.06, 0.42, 0.02, 0.04],
            dirt: [0.15, 1.0, 0.5],
            edge: [0.9, 1.3],
            occlusion: [0.04, 1.5, 2.5, 4.0],
            occlusion2: [0.6, 1.0, 0.08],
        };
        let frame = FlareFrame {
            sun: sun(Vector3::new(0.0, 0.0, -1.0)),
            settings,
            dt: 1.0 / 60.0,
            tick: 3,
        };
        let ease = ViewEase {
            slot: 5,
            step: 0.25,
        };
        let bytes = params_bytes(&frame, &camera(), ease);
        assert_eq!(bytes.len(), FLARE_FLOATS * 4);
        let f: Vec<f32> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect();
        // The light is the sun's colour times the intensity; the aspect follows.
        assert_eq!(&f[4..8], &[2.0, 2.0, 2.0, 2.0]);
        assert!((f[19] - 7.0).abs() < f32::EPSILON);
        assert_eq!(&f[44..48], &[200.0, 100.0, 1.3, 0.0]);
        // The occlusion's curve, then shrink, follow, this view's easing step and slot.
        assert_eq!(&f[48..52], &[0.04, 1.5, 2.5, 4.0]);
        assert_eq!(&f[52..56], &[0.6, 1.0, 0.25, 5.0]);
    }
}
