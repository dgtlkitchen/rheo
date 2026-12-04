//! The stand-in field's calls on `RheoGpu` (see `gpu::stand_in`). Like the stand-in itself they
//! are in the default (debug) library only, never in a release library.

use std::sync::{Arc, Mutex};

use godot::classes::Texture2Drd;
use godot::obj::Gd;
use godot::prelude::godot_api;

use super::api::RheoGpu;
use super::stand_in::{CELLS, Control, NAME, StandIn};
use super::texture::wrap_2d;

#[godot_api(secondary)]
impl RheoGpu {
    /// Switches the stand-in field on (see `gpu::stand_in`): one small window per view slot,
    /// published as `rheo_stand_in_ripples` and `rheo_stand_in_dye`. It runs no step until
    /// [`stand_in_step`](Self::stand_in_step).
    #[func]
    fn stand_in_start(&mut self) -> bool {
        self.stand_in_start_sized(i32::try_from(CELLS).unwrap_or(64))
    }

    /// The same with windows of `cells` cells per side (16 to 1024): 256 is the Low tier's grid
    /// (spec §5.4), for a cost run.
    #[func]
    fn stand_in_start_sized(&mut self, cells: i32) -> bool {
        // A stand-in that the driver turned off (a failed step) is listed as a failure: start it
        // again.
        let off = self.module_failed(NAME);
        if self.stand_in.is_some() && !off {
            return true;
        }
        let control = Arc::new(Mutex::new(Control::default()));
        let cells = u32::try_from(cells).unwrap_or(CELLS);
        if !self.add_module(Box::new(StandIn::new(Arc::clone(&control), cells))) {
            return false;
        }
        self.stand_in = Some(control);
        true
    }

    fn with_stand_in(&self, change: impl FnOnce(&mut Control)) {
        if let Some(control) = &self.stand_in
            && let Ok(mut control) = control.lock()
        {
            change(&mut control);
        }
    }

    /// Asks the stand-in field for `steps` more steps. A frame runs at most 4 (spec §5.7); the
    /// rest is carried to the next frames.
    #[func]
    fn stand_in_step(&self, steps: i32) {
        let steps = u32::try_from(steps).unwrap_or(0);
        self.with_stand_in(|control| control.steps = control.steps.saturating_add(steps));
    }

    /// Sets the share of the next step that has passed, which readers blend with (spec §5.7).
    #[func]
    fn stand_in_set_fraction(&self, fraction: f32) {
        self.with_stand_in(|control| control.fraction = fraction);
    }

    /// Moves a slot's window by whole cells with its next step.
    #[func]
    fn stand_in_move(&self, slot: i32, cells_x: i32, cells_y: i32) {
        if let Ok(slot @ 0..2) = usize::try_from(slot) {
            self.with_stand_in(|control| control.moves[slot] = [cells_x, cells_y]);
        }
    }

    /// Steps the stand-in field has run for a slot.
    #[func]
    fn stand_in_steps_done(&self, slot: i32) -> i64 {
        let mut done = 0;
        if let Ok(slot @ 0..2) = usize::try_from(slot) {
            self.with_stand_in(|control| done = i64::from(control.steps_done[slot]));
        }
        done
    }

    /// Makes every frame stamp its serial into a small texture with a compute pass, and returns
    /// that texture: red is the low byte of the serial, green the next. A scene that draws it
    /// and reads the frame back sees which frame's work it shows (spec §15.3). `null` until the
    /// stand-in field is ready.
    #[func]
    fn stand_in_stamp(&mut self, on: bool) -> Option<Gd<Texture2Drd>> {
        let mut rid = None;
        self.with_stand_in(|control| {
            control.stamp = on;
            rid = control.stamp_rid;
        });
        let rid = rid?;
        if self.stamp.is_none() {
            self.stamp = Some(wrap_2d(rid));
        }
        self.stamp.clone()
    }

    /// Changes the size of the stand-in's windows while it runs, as a tier change does: the old
    /// module goes and a new one comes in one step, its state starts empty, and the published
    /// arrays keep their wrapper objects (`get_published_texture`).
    #[func]
    fn stand_in_resize(&mut self, cells: i32) -> bool {
        if self.stand_in.is_none() {
            return false;
        }
        let control = Arc::new(Mutex::new(Control::default()));
        let cells = u32::try_from(cells).unwrap_or(CELLS);
        let module = Box::new(StandIn::new(Arc::clone(&control), cells));
        if !self.replace_module(NAME, module) {
            return false;
        }
        if let Some(stamp) = self.stamp.as_mut() {
            stamp.set_texture_rd_rid(godot::builtin::Rid::Invalid);
        }
        self.stamp = None;
        self.stand_in = Some(control);
        true
    }

    /// Switches the stand-in field off and frees what it made. Its published arrays go with it:
    /// materials that read them through the globals get 0 until it is started again.
    #[func]
    fn stand_in_stop(&mut self) -> bool {
        if self.stand_in.take().is_none() {
            return false;
        }
        if let Some(stamp) = self.stamp.as_mut() {
            stamp.set_texture_rd_rid(godot::builtin::Rid::Invalid);
        }
        self.stamp = None;
        self.remove_module(NAME)
    }
}
