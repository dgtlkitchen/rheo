//! The `RheoSky` node: draws the sky and drives the sun and moon lights from one time value
//! (WI-101), in steps taken from world time (WI-111).
#![expect(
    missing_docs,
    reason = "gdext generates undocumented accessors for #[export] fields"
)]

use godot::builtin::{Color, Vector3};
use std::sync::Arc;

use godot::classes::notify::NodeNotification;
use godot::classes::viewport::Msaa;
use godot::classes::{Compositor, DirectionalLight3D, INode, ShaderMaterial, WorldEnvironment};
use godot::global::godot_warn;
use godot::meta::ToGodot;
use godot::obj::{Gd, NewGd, WithBaseField};
use godot::prelude::{Base, GodotClass, Node, godot_api};
use rheo_sim::core::sky_time::{SkyTime, sky_time};
use rheo_sim::core::world_time::WorldTime;
use rheo_sim::math::int::{bits_u64, floor_div};
use rheo_sim::units::WorldMs;

use super::ambient::{Light, Thresholds, Tracker};
use super::atmosphere::{Palette, Tint, blended};
use super::effect::{Link, PassState, RheoSkyEffect};
use super::environment::{Physical, Step};
use super::fog;
use super::lens_flare::effect::{FlareLink, RheoLensFlareEffect};
use super::lens_flare::{FlareSun, RheoLensFlare};
use super::lights::{self, LightValues};
use super::material;
use super::values::{
    Extras, flare_sun, fog_values, light_level, light_values, pass_inputs, radiance_size,
    shaft_steps, uniforms,
};

mod compositor;
mod motion;

/// Time of day, sun, moon, stars and the sky look. A child of `RheoRig`, which hands it the
/// world time; the sky changes only when a step of `step_ms` passes (WI-111).
///
/// The plugin offers values only: it never sets the tonemapper or exposure (WI-122). The looks
/// are tuned under `AgX`, which the scene's own `Environment` chooses.
#[derive(GodotClass)]
#[class(tool, init, base = Node)]
pub struct RheoSky {
    /// The light the sun drives.
    #[export]
    sun_light: Option<Gd<DirectionalLight3D>>,
    /// The light the moon drives.
    #[export]
    moon_light: Option<Gd<DirectionalLight3D>>,
    /// The environment whose sky Rheo draws. Its background becomes Rheo's sky.
    #[export]
    world_environment: Option<Gd<WorldEnvironment>>,
    /// Game milliseconds per sky step: one game minute by default.
    #[export(range = (1000.0, 3_600_000.0))]
    #[init(val = 60_000)]
    step_ms: i64,
    /// The weather tint's colour multiplier (WI-103). White is neutral.
    #[export]
    #[init(val = Color::WHITE)]
    tint_color: Color,
    /// The weather tint's saturation; 1 is neutral.
    #[export(range = (0.0, 2.0))]
    #[init(val = 1.0)]
    tint_saturation: f32,
    /// The weather tint's brightness; 1 is neutral.
    #[export(range = (0.0, 2.0))]
    #[init(val = 1.0)]
    tint_value: f32,
    /// Darkness switches on below this light level (WI-117).
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.2)]
    dark_below: f32,
    /// Darkness switches off above this light level.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.28)]
    light_above: f32,
    /// The physical sky's brightness: an art control on the sky's own light, not exposure
    /// (WI-122). Tuned under `AgX`.
    #[export(range = (0.0, 100.0))]
    #[init(val = 12.0)]
    sky_brightness: f32,
    /// City skyglow at the horizon at night (WI-129); 0 for open country.
    #[export(range = (0.0, 2.0))]
    #[init(val = 0.35)]
    city_glow: f32,
    /// The skyglow's colour: sodium orange by default.
    #[export]
    #[init(val = Color::from_rgb(1.0, 0.62, 0.32))]
    city_glow_color: Color,
    /// The sun disc's apparent size, degrees across. Larger than the real half degree, so the
    /// sun reads on a small screen.
    #[export(range = (0.2, 20.0))]
    #[init(val = 5.0)]
    sun_size: f32,
    /// The moon disc's apparent size, degrees across.
    #[export(range = (0.2, 20.0))]
    #[init(val = 5.5)]
    moon_size: f32,
    /// Night airglow, faint green near the horizon (WI-129).
    #[export(range = (0.0, 2.0))]
    #[init(val = 1.0)]
    airglow: f32,
    /// How fast the stars twinkle, in twinkles per game minute (WI-129); 0 holds them still. The
    /// twinkle follows world time, so a game that runs its clock fast wants a low value.
    #[export(range = (0.0, 60.0))]
    #[init(val = 6.0)]
    star_twinkle: f32,
    /// The view slot this sky draws for (spec §5.9): 0 for the main view. The sky writes the
    /// slot's world time to `rheo_view_state` every frame, until the rig takes that over (WT-008).
    #[export(range = (0.0, 1.0))]
    view_slot: i32,
    /// Whether Rheo drives the environment's fog from the sky (research 15 §7.3.5).
    #[export]
    #[init(val = true)]
    drive_fog: bool,
    /// Whether Rheo's own fog and light-shaft pass replaces Godot's fog (WI-131, WI-132). It
    /// needs a rendering device; without one Godot's fog is driven instead.
    #[export]
    #[init(val = true)]
    fog_pass: bool,
    /// Light shafts: off, or the taps of each of their three blur passes (Low 5 for the Deck,
    /// Medium 6, High 8).
    #[export(enum = (Off = 0, Low = 1, Medium = 2, High = 3))]
    #[init(val = 2)]
    shaft_quality: i32,
    /// Texels per face of the sky light's radiance map: 64 on Low, 128 Medium, 256 High. The
    /// values are Godot's `Sky.RadianceSize`.
    #[export(enum = (Size32 = 0, Size64 = 1, Size128 = 2, Size256 = 3, Size512 = 4))]
    #[init(val = 2)]
    radiance_size: i32,
    /// The sun's lens flare (WI-133): every value is in the resource. Empty, or turned off in
    /// the resource, for no flare (the Low tier).
    #[export]
    #[init(val = Some(RheoLensFlare::new_gd()))]
    lens_flare: Option<Gd<RheoLensFlare>>,
    seed: i64,
    day: i64,
    time_of_day_ms: i64,
    applied: Option<Applied>,
    material: Option<Gd<ShaderMaterial>>,
    tracker: Tracker,
    sky: Option<SkyTime>,
    light: Option<Light>,
    palette: Option<Palette>,
    physical: Physical,
    step: Option<Step>,
    serial: f32,
    link: Arc<Link>,
    effect: Option<Gd<RheoSkyEffect>>,
    /// Effects whose kernel did not load: they are not tried again.
    failed: Failed,
    /// Which effects sit in the environment's compositor, and the compositor that was there
    /// before.
    installed: Installed,
    flare_link: Arc<FlareLink>,
    flare_effect: Option<Gd<RheoLensFlareEffect>>,
    flare_sun: Option<FlareSun>,
    pass_state: Option<PassState>,
    radiance_applied: Option<i32>,
    /// The world time at the last frame, to see how fast time runs.
    last_world_ms: Option<i64>,
    /// The directions the sun's and moon's light travel at the exact world time (WX-41).
    travel: Option<(Vector3, Vector3)>,
    base: Base<Node>,
}

/// What the last refresh drew, to skip refreshes that would change nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Applied {
    seed: i64,
    day: i64,
    step: i64,
    step_ms: i64,
    tint: Tint,
    knobs: Knobs,
}

/// Effects whose kernel did not load.
#[derive(Clone, Copy, Debug, Default)]
struct Failed {
    sky: bool,
    flare: bool,
}

/// Where the effects are.
#[derive(Default)]
enum Installed {
    /// Not in a compositor.
    #[default]
    No,
    /// In the environment's compositor: the fog and shaft pass, the flare, or both; this
    /// compositor (or none) was there before.
    Yes {
        prior: Option<Gd<Compositor>>,
        sky: bool,
        flare: bool,
    },
}

/// The inspector values a refresh reads: a change to any of them refreshes the sky at once, so a
/// tier change or an edit with the clock stopped shows without waiting for a step.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Knobs {
    sky_brightness: f32,
    city_glow: f32,
    city_glow_color: Color,
    airglow: f32,
    sun_size: f32,
    moon_size: f32,
    star_twinkle: f32,
    view_slot: i32,
    drive_fog: bool,
    fog_pass: bool,
    shaft_quality: i32,
    radiance_size: i32,
    dark_below: f32,
    light_above: f32,
    /// The viewport's MSAA: it moves the pass after the transparent pass.
    msaa: bool,
}

#[godot_api]
impl INode for RheoSky {
    fn ready(&mut self) {
        motion::start_gpu_driver();
        // A parent rig hands over the real time from its own ready, a moment later. Drawing
        // here would show seed 0, day 0 at midnight first and raise false signals, so the first
        // refresh waits until the end of the frame and runs only if no time arrived.
        self.base_mut().call_deferred("refresh_if_unset", &[]);
    }

    fn process(&mut self, _delta: f64) {
        if self.applied.is_some() && self.applied != self.wanted() {
            self.refresh();
        }
        self.prepare_next_step();
        self.follow_time();
        self.update_flare();
    }

    fn exit_tree(&mut self) {
        self.uninstall_effects();
        self.restore_godot_fog();
    }

    fn on_notification(&mut self, what: NodeNotification) {
        match what {
            // Keep per-step state out of the saved scene: the sky's uniforms, the effects in the
            // compositor and Godot's fog switched off. They come back right after the save.
            NodeNotification::EDITOR_PRE_SAVE => {
                if let Some(m) = self.material.as_mut() {
                    material::clear(m);
                }
                self.uninstall_effects();
                self.restore_godot_fog();
            }
            NodeNotification::EDITOR_POST_SAVE => {
                self.applied = None;
                self.refresh();
            }
            _ => {}
        }
    }
}

#[godot_api]
impl RheoSky {
    /// The light changed enough for the game to refresh its reflection probes (WI-123).
    #[signal]
    fn light_changed();

    /// Darkness switched on or off: lamps and windows follow it (WI-117).
    #[signal]
    fn darkness_changed(dark: bool);

    /// Sets the world time. The sky refreshes only when this crosses a step.
    #[func]
    pub fn set_world_time(&mut self, seed: i64, day: i64, time_of_day_ms: i64) {
        self.seed = seed;
        self.day = day;
        self.time_of_day_ms = time_of_day_ms;
        self.publish_time();
        // The pass finished building or failed since the last step: redraw the fog.
        if self.effect.is_some() && self.pass_state != Some(self.link.state()) {
            self.applied = None;
        }
        if self.applied != self.wanted() {
            self.refresh();
        }
    }

    /// Draws the sky once if no world time arrived since it entered the tree.
    #[func]
    fn refresh_if_unset(&mut self) {
        if self.applied.is_none() {
            self.refresh();
        }
    }

    /// A jump in time (a seek or a cut): the next refresh raises both signals afresh.
    #[func]
    pub fn time_jumped(&mut self) {
        self.tracker.reset();
        self.applied = None;
        self.refresh();
    }

    /// The light reaching the ground at the current step, about 1 at a clear noon.
    #[func]
    fn light_level(&self) -> f32 {
        self.light.map_or(0.0, |l| l.level)
    }

    /// Whether it is dark (WI-117).
    #[func]
    fn is_dark(&self) -> bool {
        self.tracker.is_dark()
    }

    /// The current step of the day: the milliseconds since midnight divided by `step_ms`.
    #[func]
    fn step_index(&self) -> i64 {
        self.wanted().map_or(0, |a| a.step)
    }

    /// The sky colour at the horizon, offered for fog (WT-006).
    #[func]
    fn horizon_color(&self) -> Color {
        self.step.as_ref().map_or(Color::BLACK, |s| {
            let h = s.horizon * self.sky_brightness;
            Color::from_rgb(h.0, h.1, h.2)
        })
    }

    /// The direction the main light travels, at the exact world time (WX-41).
    #[func]
    fn light_direction(&self) -> Vector3 {
        let stepped = self.light.map_or(Vector3::DOWN, |l| l.direction);
        match self.travel {
            // The step chose the main light; the frame gives its direction.
            Some((sun, moon)) if stepped.dot(sun) >= stepped.dot(moon) => sun,
            Some((_, moon)) => moon,
            None => stepped,
        }
    }

    /// Draws the step's fog: through Rheo's pass when it runs, else through Godot's fog.
    fn drive_fog_from(&mut self, sky: &SkyTime, step: Option<&Step>, sun: &LightValues) {
        let flare = matches!(self.installed, Installed::Yes { flare: true, .. });
        self.sync_effects(self.fog_pass && self.drive_fog, flare);
        let msaa = self.knobs().msaa;
        if let Some(effect) = self.effect.as_mut() {
            RheoSkyEffect::follow_msaa(effect, msaa);
        }
        let env = self
            .world_environment
            .as_ref()
            .and_then(|w| w.get_environment());
        let (Some(s), Some(mut env)) = (step, env) else {
            self.link.set(None);
            return;
        };
        if !self.drive_fog {
            self.link.set(None);
            return;
        }
        let state =
            matches!(self.installed, Installed::Yes { sky: true, .. }).then(|| self.link.state());
        self.pass_state = state;
        if self.fog_pass && state == Some(PassState::Ready) {
            env.set_fog_enabled(false);
            self.link.set(Some(fog::pass(&pass_inputs(
                sky,
                s,
                self.sky_brightness,
                sun,
                shaft_steps(self.shaft_quality),
            ))));
        } else {
            self.link.set(None);
            fog::apply(&mut env, &fog_values(sky, s, self.sky_brightness));
        }
    }

    /// Turns Godot's fog back on with the current step's values, when Rheo drives the fog.
    fn restore_godot_fog(&mut self) {
        if !self.drive_fog {
            return;
        }
        let (Some(sky), Some(step)) = (self.sky.as_ref(), self.step.as_ref()) else {
            return;
        };
        let values = fog_values(sky, step, self.sky_brightness);
        if let Some(mut env) = self
            .world_environment
            .as_ref()
            .and_then(|w| w.get_environment())
        {
            fog::apply(&mut env, &values);
        }
    }

    fn knobs(&self) -> Knobs {
        Knobs {
            sky_brightness: self.sky_brightness,
            city_glow: self.city_glow,
            city_glow_color: self.city_glow_color,
            airglow: self.airglow,
            sun_size: self.sun_size,
            moon_size: self.moon_size,
            star_twinkle: self.star_twinkle,
            view_slot: self.view_slot,
            drive_fog: self.drive_fog,
            fog_pass: self.fog_pass,
            shaft_quality: self.shaft_quality,
            radiance_size: self.radiance_size,
            dark_below: self.dark_below,
            light_above: self.light_above,
            msaa: self
                .base()
                .get_viewport()
                .is_some_and(|v| v.get_msaa_3d() != Msaa::DISABLED),
        }
    }

    fn tint(&self) -> Tint {
        Tint {
            color: self.tint_color,
            saturation: self.tint_saturation,
            value: self.tint_value,
        }
    }

    fn wanted(&self) -> Option<Applied> {
        let step_ms = self.step_ms.max(1);
        let t = WorldTime::normalised(self.day, WorldMs(self.time_of_day_ms)).ok()?;
        let step = floor_div(t.time_of_day.0, step_ms).ok()?;
        Some(Applied {
            seed: self.seed,
            day: t.day,
            step,
            step_ms,
            tint: self.tint(),
            knobs: self.knobs(),
        })
    }

    /// Recomputes the sky at the current step and applies it.
    #[func]
    pub fn refresh(&mut self) {
        let Some(want) = self.wanted() else {
            return;
        };
        let ms = want.step.saturating_mul(want.step_ms);
        let Ok(sky) = sky_time(bits_u64(want.seed), want.day, WorldMs(ms)) else {
            return;
        };
        if self.material.is_none() {
            self.material = self
                .world_environment
                .as_ref()
                .and_then(|w| w.get_environment())
                .and_then(|mut env| material::ensure(&mut env));
            if self.material.is_none() && self.world_environment.is_some() {
                godot_warn!("RheoSky: cannot load {}", material::SHADER_PATH);
            }
        }
        if self.radiance_applied != Some(self.radiance_size)
            && let Some(env) = self
                .world_environment
                .as_ref()
                .and_then(|w| w.get_environment())
        {
            material::configure_radiance(&env, radiance_size(self.radiance_size));
            self.radiance_applied = Some(self.radiance_size);
        }
        let tint = want.tint;
        let pal = blended(&sky);
        let step = self.physical.step(&sky);
        let (sun, moon) = light_values(&sky, &pal, tint, step.as_ref());
        self.serial = (self.serial + 1.0) % 1024.0;
        let extras = Extras {
            sky_scale: self.sky_brightness,
            city_glow: self.city_glow,
            city_glow_color: self.city_glow_color,
            airglow: self.airglow,
            serial: self.serial,
            twinkle: self.star_twinkle,
            view_slot: self.view_slot,
            sun_size: self.sun_size,
            moon_size: self.moon_size,
        };
        if let Some(m) = self.material.as_mut() {
            material::apply(m, &uniforms(&sky, &pal, tint, step.as_ref(), &extras, &sun));
        }
        if let Some(l) = self.sun_light.as_mut() {
            lights::apply(l, &sun);
        }
        if let Some(l) = self.moon_light.as_mut() {
            lights::apply(l, &moon);
        }
        self.flare_sun = Some(flare_sun(&sky, &sun, self.sun_size));
        self.drive_fog_from(&sky, step.as_ref(), &sun);
        self.step = step;
        let light = light_level(&pal, &sun, &moon, tint);
        let thresholds = Thresholds {
            dark_below: self.dark_below,
            light_above: self.light_above.max(self.dark_below),
            ..Thresholds::default()
        };
        let raised = self.tracker.step(light, &thresholds);
        self.sky = Some(sky);
        self.palette = Some(pal);
        self.light = Some(light);
        self.applied = Some(want);
        self.follow_time();
        // Deferred, so a handler may call back into the sky or the rig while they are bound.
        if raised.light_changed {
            self.base_mut()
                .call_deferred("emit_signal", &["light_changed".to_variant()]);
        }
        if let Some(dark) = raised.darkness {
            self.base_mut().call_deferred(
                "emit_signal",
                &["darkness_changed".to_variant(), dark.to_variant()],
            );
        }
    }
}
