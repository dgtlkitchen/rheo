//! How `RheoSky` puts its effects (`RheoSkyEffect`, `RheoLensFlareEffect`) in the environment's
//! compositor and takes them out again, and how it hands the flare its values each frame.

use godot::builtin::Array;
use godot::classes::{Compositor, CompositorEffect, Engine};
use godot::obj::{Gd, NewGd, Singleton, WithBaseField};

use super::{Installed, RheoSky};
use crate::sky::effect::RheoSkyEffect;
use crate::sky::lens_flare::FlareFrame;
use crate::sky::lens_flare::effect::RheoLensFlareEffect;

impl RheoSky {
    /// Puts the wanted effects in the environment's compositor, in place of any earlier Rheo
    /// effects, and remembers the compositor that was there. A compositor saved as its own file
    /// is copied first, so the file is never changed. An effect whose kernel did not load is
    /// left out and not tried again.
    pub(super) fn sync_effects(&mut self, sky: bool, flare: bool) {
        let sky = sky && self.ensure_sky_effect();
        let flare = flare && self.ensure_flare_effect();
        let current = match &self.installed {
            Installed::No => (false, false),
            Installed::Yes { sky, flare, .. } => (*sky, *flare),
        };
        if current == (sky, flare) {
            return;
        }
        if !sky && !flare {
            self.uninstall_effects();
            return;
        }
        let Some(mut world) = self.world_environment.clone() else {
            return;
        };
        let was_installed = matches!(self.installed, Installed::Yes { .. });
        let prior = match std::mem::take(&mut self.installed) {
            Installed::Yes { prior, .. } => prior,
            Installed::No => world.get_compositor(),
        };
        let mut compositor = if was_installed {
            world.get_compositor().unwrap_or_else(Compositor::new_gd)
        } else {
            match prior.as_ref() {
                Some(c) if is_file_resource(c) => c.duplicate_resource(),
                Some(c) => c.clone(),
                None => Compositor::new_gd(),
            }
        };
        let mut effects = without_ours(&compositor);
        if sky && let Some(e) = self.effect.clone() {
            effects.push(&e.upcast::<CompositorEffect>());
        }
        if flare && let Some(e) = self.flare_effect.clone() {
            effects.push(&e.upcast::<CompositorEffect>());
        }
        compositor.set_compositor_effects(&effects);
        world.set_compositor(&compositor);
        self.installed = Installed::Yes { prior, sky, flare };
        if !sky {
            self.link.set(None);
            self.pass_state = None;
        }
        if !flare {
            self.flare_link.set(None);
        }
    }

    /// Takes Rheo's effects out again and puts back the compositor that was there before.
    ///
    /// With no record of an install (a library reload in the editor drops it, while the
    /// compositor keeps the effects), Rheo's effects are still taken out of whatever compositor
    /// is there, and a compositor left empty is dropped, so a saved scene never holds them.
    pub(super) fn uninstall_effects(&mut self) {
        self.link.set(None);
        self.flare_link.set(None);
        let installed = std::mem::take(&mut self.installed);
        self.pass_state = None;
        let Some(mut world) = self.world_environment.clone() else {
            return;
        };
        let restore = match installed {
            Installed::Yes { prior, .. } => prior,
            Installed::No => world.get_compositor(),
        };
        match restore {
            Some(mut c) => {
                let effects = without_ours(&c);
                if effects.is_empty() && !is_file_resource(&c) {
                    world.set_compositor(Gd::<Compositor>::null_arg());
                } else {
                    c.set_compositor_effects(&effects);
                    world.set_compositor(&c);
                }
            }
            None => world.set_compositor(Gd::<Compositor>::null_arg()),
        }
    }

    /// Hands the flare its values for the next frames, and installs or removes it when it was
    /// turned on or off. Every frame, so an edit to the flare resource shows at once.
    pub(super) fn update_flare(&mut self) {
        let mut settings = self.lens_flare.as_ref().and_then(|f| f.bind().settings());
        let engine = Engine::singleton();
        // The editor draws only when something changes: eased visibility would stop half way.
        if engine.is_editor_hint()
            && let Some(s) = settings.as_mut()
        {
            s.occlusion2[2] = 0.0;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a frame step in seconds is stored as the nearest f32"
        )]
        let dt = self.base().get_process_delta_time() as f32;
        let frame = match (settings, self.flare_sun) {
            (Some(settings), Some(sun)) => Some(FlareFrame {
                sun,
                settings,
                dt,
                tick: engine.get_process_frames(),
            }),
            _ => None,
        };
        let installed = matches!(self.installed, Installed::Yes { flare: true, .. });
        if frame.is_some() != installed && !(frame.is_some() && self.failed.flare) {
            let sky = matches!(self.installed, Installed::Yes { sky: true, .. });
            self.sync_effects(sky, frame.is_some());
        }
        self.flare_link.set(frame);
    }

    fn ensure_sky_effect(&mut self) -> bool {
        if self.effect.is_none() && !self.failed.sky {
            self.effect = RheoSkyEffect::create(&self.link);
            self.failed.sky = self.effect.is_none();
        }
        self.effect.is_some()
    }

    fn ensure_flare_effect(&mut self) -> bool {
        if self.flare_effect.is_none() && !self.failed.flare {
            self.flare_effect = RheoLensFlareEffect::create(&self.flare_link);
            self.failed.flare = self.flare_effect.is_none();
        }
        self.flare_effect.is_some()
    }
}

/// A compositor's effects without Rheo's own.
fn without_ours(c: &Gd<Compositor>) -> Array<Gd<CompositorEffect>> {
    c.get_compositor_effects()
        .iter_shared()
        .filter(|e| {
            e.clone().try_cast::<RheoSkyEffect>().is_err()
                && e.clone().try_cast::<RheoLensFlareEffect>().is_err()
        })
        .collect()
}

/// Whether a resource is saved as a file of its own, not inside a scene.
fn is_file_resource(c: &Gd<Compositor>) -> bool {
    let path = c.get_path().to_string();
    !path.is_empty() && !path.contains("::")
}
