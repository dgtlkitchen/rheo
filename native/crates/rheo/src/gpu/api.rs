//! `RheoGpu`: the GPU driver's main-thread owner and its debug interface.
//!
//! An engine singleton, registered when the library loads. It owns the frame driver
//! (`gpu::driver`) once [`start`](RheoGpu::start) is called, receives
//! `RenderingServer.frame_pre_draw`, and keeps the `Texture2DRD` and `Texture2DArrayRD` wrappers
//! that hand the view-state texture and the published arrays to global shader parameters. The
//! rig starts it with the field (WT-008, WT-035); until then tools and tests do.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use godot::builtin::{Callable, GString, PackedStringArray, Rid, VarDictionary, Variant};
use godot::classes::rendering_device::DataFormat;
use godot::classes::rendering_server::GlobalShaderParameterType;
use godot::classes::{
    Engine, Object, ProjectSettings, RenderingServer, Texture2DArrayRd, Texture2Drd,
};
use godot::meta::ToGodot;
use godot::obj::{Base, Gd, Singleton, WithBaseField};
use godot::prelude::{GodotClass, godot_api};

use super::driver::{Driver, RenderModule};
use super::memory;
use super::texture::{format_by_name, wrap_2d, wrap_array};
use super::timestamps;
use super::view_slots::{MAX_SLOTS, ViewTexture};

/// The engine singleton name, also the class name.
pub const NAME: &str = "RheoGpu";

/// Globals this process added to the `RenderingServer` at run time. The server can only list its
/// globals in the editor, so Rheo keeps its own record.
static ADDED_GLOBALS: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// Sets a sampler global to `value`, adding it first if neither the project's settings
/// (`shader_globals/<name>`, written when the plugin is enabled) nor this process has it yet.
fn set_global(name: &'static str, kind: GlobalShaderParameterType, value: &Variant) {
    let mut server = RenderingServer::singleton();
    let in_project = ProjectSettings::singleton().has_setting(&format!("shader_globals/{name}"));
    let added = ADDED_GLOBALS
        .lock()
        .is_ok_and(|mut added| !added.insert(name));
    if in_project || added {
        server.global_shader_parameter_set(name, value);
    } else {
        server.global_shader_parameter_add(name, kind, value);
    }
}

/// A wrapper that a global shader parameter holds.
enum Wrapper {
    Plain(Gd<Texture2Drd>),
    Array(Gd<Texture2DArrayRd>),
}

/// The GPU frame driver's owner and debug interface.
///
/// ```gdscript
/// RheoGpu.start()
/// await get_tree().process_frame
/// print(RheoGpu.get_format_report())
/// print(RheoGpu.get_last_frame_passes())  # the passes of the last frame, in order
/// ```
#[derive(GodotClass)]
#[class(no_init, base = Object)]
pub struct RheoGpu {
    base: Base<Object>,
    driver: Option<Driver>,
    wrappers: BTreeMap<&'static str, Wrapper>,
    forced_off: Vec<DataFormat>,
    /// The stand-in field's orders and its stamp texture (`gpu::stand_in_api`).
    #[cfg(feature = "stand_in")]
    pub(super) stand_in: Option<std::sync::Arc<Mutex<super::stand_in::Control>>>,
    #[cfg(feature = "stand_in")]
    pub(super) stamp: Option<Gd<Texture2Drd>>,
}

#[godot_api]
impl RheoGpu {
    /// Starts the frame driver: builds every kernel, probes the formats and hooks
    /// `RenderingServer.frame_pre_draw`. Returns whether it runs. A second call does nothing.
    #[func]
    fn start(&mut self) -> bool {
        if self.driver.is_some() {
            return true;
        }
        if RenderingServer::singleton()
            .get_rendering_device()
            .is_none()
        {
            godot::global::godot_warn!(
                "Rheo: no rendering device (headless, or the Compatibility renderer); the GPU modules stay off"
            );
            return false;
        }
        self.driver = Some(Driver::start(self.forced_off.clone()));
        let hook = Callable::from_object_method(&self.to_gd(), "_on_frame_pre_draw");
        RenderingServer::singleton().connect("frame_pre_draw", &hook);
        self.sync_wrappers();
        true
    }

    /// Stops the driver and frees everything it made, in the fixed order.
    #[func]
    fn stop(&mut self) {
        let Some(driver) = self.driver.take() else {
            return;
        };
        let hook = Callable::from_object_method(&self.to_gd(), "_on_frame_pre_draw");
        RenderingServer::singleton().disconnect("frame_pre_draw", &hook);
        // Wrappers let go of their textures before the textures are freed.
        for wrapper in self.wrappers.values_mut() {
            match wrapper {
                Wrapper::Plain(texture) => texture.set_texture_rd_rid(Rid::Invalid),
                Wrapper::Array(texture) => texture.set_texture_rd_rid(Rid::Invalid),
            }
        }
        self.wrappers.clear();
        #[cfg(feature = "stand_in")]
        {
            if let Some(stamp) = self.stamp.as_mut() {
                stamp.set_texture_rd_rid(Rid::Invalid);
            }
            self.stamp = None;
            self.stand_in = None;
        }
        driver.shutdown();
    }

    /// Whether the driver runs.
    #[func]
    fn is_running(&self) -> bool {
        self.driver.is_some()
    }

    /// Whether the kernels are built and the probe has run. Under the "Separate" thread model
    /// that happens on the render thread, a moment after [`start`](Self::start).
    #[func]
    fn is_ready(&self) -> bool {
        self.driver.as_ref().is_some_and(Driver::ready)
    }

    /// The frame-driver hook, connected to `RenderingServer.frame_pre_draw`. Not for scripts: a
    /// call from anywhere else would queue a second job for the frame.
    #[func]
    fn _on_frame_pre_draw(&mut self) {
        self.sync_wrappers();
        if let Some(driver) = self.driver.as_mut() {
            driver.frame_pre_draw();
        }
    }

    /// The serial of the last frame queued: 1 for the first frame after `start`.
    #[func]
    fn get_frame(&self) -> i64 {
        self.driver
            .as_ref()
            .map_or(0, |d| i64::try_from(d.frame()).unwrap_or(i64::MAX))
    }

    /// The passes the render thread recorded in its last frame, in order, each as
    /// `module/domain/step/group/label`. Empty for a frame with no work.
    #[func]
    fn get_last_frame_passes(&self) -> PackedStringArray {
        self.driver
            .as_ref()
            .map_or_else(PackedStringArray::new, |d| {
                d.report()
                    .passes
                    .iter()
                    .map(|p| GString::from(&p.line()))
                    .collect()
            })
    }

    /// The serial of the frame [`get_last_frame_passes`](Self::get_last_frame_passes) belongs to.
    #[func]
    fn get_last_recorded_frame(&self) -> i64 {
        self.driver
            .as_ref()
            .map_or(0, |d| i64::try_from(d.recorded().0).unwrap_or(i64::MAX))
    }

    /// The format probe's result: one line per layer of spec §5.3, and one per module that is off.
    #[func]
    fn get_format_report(&self) -> PackedStringArray {
        self.driver
            .as_ref()
            .map_or_else(PackedStringArray::new, |d| {
                d.report().formats.iter().map(GString::from).collect()
            })
    }

    /// Kernels that did not build and modules that turned off, each with its reason.
    #[func]
    fn get_failures(&self) -> PackedStringArray {
        self.driver
            .as_ref()
            .map_or_else(PackedStringArray::new, |d| {
                d.report().failures.iter().map(GString::from).collect()
            })
    }

    /// A debug hook for the fallbacks of spec §13: the probe of the next `start` treats `format`
    /// (`r16f`, `rg16f`, `r32f`, `rg32f`, `rgba32f`, `rgba8`, ...) as unsupported.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn force_format_unsupported(&mut self, format: GString) -> bool {
        match format_by_name(&format.to_string()) {
            Some(format) => {
                if !self.forced_off.contains(&format) {
                    self.forced_off.push(format);
                }
                true
            }
            None => false,
        }
    }

    /// Forgets every forced format.
    #[func]
    fn clear_forced_formats(&mut self) {
        self.forced_off.clear();
    }

    /// GPU memory Rheo holds, in bytes per label, plus `total`: what the main device holds, without
    /// the labels of local devices (`local:...`, bakes and kernel tests).
    #[func]
    #[expect(
        clippy::unused_self,
        reason = "a method so GDScript can call it on the singleton"
    )]
    fn get_memory_usage(&self) -> VarDictionary {
        let mut usage = VarDictionary::new();
        for (label, bytes) in memory::usage() {
            usage.set(label, i64::try_from(bytes).unwrap_or(i64::MAX));
        }
        let total = memory::usage()
            .iter()
            .filter(|(label, _)| !label.starts_with("local:"))
            .fold(0_u64, |sum, (_, bytes)| sum.saturating_add(*bytes));
        usage.set("total", i64::try_from(total).unwrap_or(i64::MAX));
        usage
    }

    /// The GPU time of each module's passes in the newest frame the device has reported, in
    /// milliseconds per module. Always 0 on Godot 4.7.2's Metal driver (E23). The render thread
    /// reads the timestamps only while someone asks: the first call returns nothing, and calls
    /// in the following frames return the figures.
    #[func]
    #[expect(
        clippy::unused_self,
        reason = "a method so GDScript can call it on the singleton"
    )]
    fn get_timestamps(&self) -> VarDictionary {
        let mut times = VarDictionary::new();
        timestamps::request();
        for time in timestamps::latest().1 {
            times.set(time.group.as_str(), time.ms);
        }
        times
    }

    /// The CPU time each module spent recording the last frame, in milliseconds per module.
    #[func]
    fn get_cpu_times(&self) -> VarDictionary {
        let mut times = VarDictionary::new();
        if let Some(driver) = &self.driver {
            for (module, ms) in driver.report().cpu_ms {
                times.set(module, ms);
            }
        }
        times
    }

    /// Takes (`true`) or gives back (`false`) view slot 1, the clip export's (spec §5.9). Its
    /// layers exist only while it is in use.
    #[func]
    fn set_second_view_slot(&mut self, in_use: bool) -> bool {
        let Some(driver) = self.driver.as_mut() else {
            return false;
        };
        driver.set_slots(if in_use { MAX_SLOTS } else { 1 });
        self.sync_wrappers();
        true
    }

    /// View slots in use: 1 or 2.
    #[func]
    fn get_view_slots(&self) -> i64 {
        self.driver
            .as_ref()
            .map_or(0, |d| i64::from(d.recorded().1))
    }

    /// The wrapper that holds a published array, as its global shader parameter does; `null` if
    /// there is none by that name. The object stays the same while the array exists, also when
    /// the texture behind it is made again (a tier change, view slot 1 taken or given back).
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn get_published_texture(&self, global: GString) -> Option<Gd<Texture2DArrayRd>> {
        let name = global.to_string();
        match self.wrappers.iter().find(|(key, _)| **key == name) {
            Some((_, Wrapper::Array(texture))) => Some(texture.clone()),
            _ => None,
        }
    }

    /// The layers of a published array (two per slot in use), or 0 if there is none by that name.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn get_published_layers(&self, global: GString) -> i64 {
        let name = global.to_string();
        match self.wrappers.iter().find(|(key, _)| **key == name) {
            Some((_, Wrapper::Array(texture))) => i64::from(texture.get_layers()),
            _ => 0,
        }
    }
}

impl RheoGpu {
    /// The singleton, for Rheo's own modules. Main thread.
    pub fn singleton() -> Option<Gd<Self>> {
        Engine::singleton()
            .get_singleton(NAME)
            .and_then(|object| object.try_cast::<Self>().ok())
    }

    /// Adds a module's render-thread half to the running driver; `false` if the driver is not
    /// started. The module's `prepare` runs on the render thread, and a module that fails there
    /// is listed by `get_failures`.
    pub fn add_module(&mut self, module: Box<dyn RenderModule>) -> bool {
        let Some(driver) = self.driver.as_mut() else {
            return false;
        };
        driver.add_module(module);
        self.sync_wrappers();
        true
    }

    /// Whether the driver lists a failure of the module `name` (it was turned off).
    pub fn module_failed(&self, name: &str) -> bool {
        let prefix = format!("{name}:");
        self.driver
            .as_ref()
            .is_some_and(|d| d.report().failures.iter().any(|f| f.starts_with(&prefix)))
    }

    /// Removes the module named `old` and adds `module` in one step; `false` if the driver is not
    /// started. A tier change is this: the arrays the new module registers under the old names
    /// keep their wrapper objects, so a material that holds one keeps working.
    pub fn replace_module(&mut self, old: &'static str, module: Box<dyn RenderModule>) -> bool {
        let Some(driver) = self.driver.as_mut() else {
            return false;
        };
        driver.replace_module(Some(old), module);
        self.sync_wrappers();
        true
    }

    /// Removes a module by name; `false` if the driver is not started. Its published arrays go
    /// with it: their globals keep an empty texture, and readers get 0 (`rheo_view_sample`).
    pub fn remove_module(&mut self, name: &'static str) -> bool {
        let Some(driver) = self.driver.as_mut() else {
            return false;
        };
        driver.remove_module(name);
        self.sync_wrappers();
        true
    }

    /// Sets one texel of a view slot's row of `rheo_view_state` (the columns are in
    /// `gpu::view_slots`); `false` if the driver is not started. Main thread.
    pub fn set_view_texel(&mut self, slot: u32, column: u32, value: [f32; 4]) -> bool {
        let Some(driver) = self.driver.as_mut() else {
            return false;
        };
        driver.set_view_texel(slot, column, value);
        true
    }

    /// Points the wrappers at the textures the render thread reported, and makes sure each one's
    /// global shader parameter exists and holds its wrapper. Main thread.
    fn sync_wrappers(&mut self) {
        let Some((generation, textures)) =
            self.driver.as_mut().and_then(Driver::take_view_textures)
        else {
            return;
        };
        // A wrapper whose array is gone lets go of its texture before the texture is freed.
        self.wrappers.retain(|name, wrapper| {
            let kept = textures.iter().any(|texture| texture.name == *name);
            if !kept {
                match wrapper {
                    Wrapper::Plain(texture) => texture.set_texture_rd_rid(Rid::Invalid),
                    Wrapper::Array(texture) => texture.set_texture_rd_rid(Rid::Invalid),
                }
            }
            kept
        });
        for ViewTexture { name, rid, layers } in textures {
            match self.wrappers.get_mut(name) {
                Some(Wrapper::Plain(texture)) => {
                    if texture.get_texture_rd_rid() != rid {
                        texture.set_texture_rd_rid(rid);
                    }
                }
                Some(Wrapper::Array(texture)) => {
                    if texture.get_texture_rd_rid() != rid {
                        texture.set_texture_rd_rid(rid);
                    }
                }
                None => {
                    let (wrapper, value, kind): (Wrapper, Variant, GlobalShaderParameterType) =
                        if layers == 0 {
                            let texture = wrap_2d(rid);
                            let value = texture.to_variant();
                            (
                                Wrapper::Plain(texture),
                                value,
                                GlobalShaderParameterType::SAMPLER2D,
                            )
                        } else {
                            let texture = wrap_array(rid);
                            let value = texture.to_variant();
                            (
                                Wrapper::Array(texture),
                                value,
                                GlobalShaderParameterType::SAMPLER2DARRAY,
                            )
                        };
                    set_global(name, kind, &value);
                    self.wrappers.insert(name, wrapper);
                }
            }
        }
        // The wrappers have moved: what they showed before can be freed now.
        if let Some(driver) = self.driver.as_mut() {
            driver.acknowledge_views(generation);
        }
    }
}
/// Registers the singleton. Called once at the scene stage.
pub fn install() {
    let mut engine = Engine::singleton();
    if engine.has_singleton(NAME) {
        return;
    }
    let gpu = Gd::from_init_fn(|base| RheoGpu {
        base,
        driver: None,
        wrappers: BTreeMap::new(),
        forced_off: Vec::new(),
        #[cfg(feature = "stand_in")]
        stand_in: None,
        #[cfg(feature = "stand_in")]
        stamp: None,
    });
    engine.register_singleton(NAME, &gpu.upcast::<Object>());
}

/// Stops the driver, then unregisters and frees the singleton if `install` registered it.
pub fn uninstall() {
    let mut engine = Engine::singleton();
    if !engine.has_singleton(NAME) {
        return;
    }
    if let Some(Ok(mut gpu)) = engine.get_singleton(NAME).map(Gd::try_cast::<RheoGpu>) {
        gpu.bind_mut().stop();
        // Under the "Separate" thread model the frees are queued: wait for them before the
        // library goes.
        RenderingServer::singleton().force_sync();
        engine.unregister_singleton(NAME);
        gpu.free();
    }
}
