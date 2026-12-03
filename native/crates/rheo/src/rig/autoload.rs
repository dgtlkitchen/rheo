//! The `Rheo` singleton: an always-on, process-wide access point (RQ-38, revising WX-27).
//!
//! It is registered as an engine singleton when the library loads at the scene stage, so GDScript
//! can name it bare (`Rheo.version()`), and unregistered when the library unloads. It holds no
//! state of its own: WT-008 adds the active-rig lookup, the forwarding of `set_clock` and
//! `set_tier`, and the relay of rig signals. No autoload scene or project setting is needed.

use godot::classes::{Engine, Object};
use godot::obj::{NewAlloc, Singleton};
use godot::prelude::{GString, GodotClass, godot_api};

/// The engine singleton name, also the class name.
pub const NAME: &str = "Rheo";

/// Rheo's process-wide access point for game code.
#[derive(GodotClass)]
#[class(init, base = Object)]
pub struct Rheo;

#[godot_api]
impl Rheo {
    /// Rheo's version.
    #[func]
    #[expect(
        clippy::unused_self,
        reason = "a method so GDScript can call it on the singleton"
    )]
    fn version(&self) -> GString {
        GString::from(env!("CARGO_PKG_VERSION"))
    }
}

/// Registers the singleton. Called once at the scene stage.
pub fn install() {
    let mut engine = Engine::singleton();
    if engine.has_singleton(NAME) {
        return;
    }
    engine.register_singleton(NAME, &Rheo::new_alloc().upcast::<Object>());
}

/// Unregisters and frees the singleton if `install` registered it.
pub fn uninstall() {
    let mut engine = Engine::singleton();
    if !engine.has_singleton(NAME) {
        return;
    }
    // Only a singleton this module registered: another object under the same name stays.
    if let Some(Ok(rheo)) = engine
        .get_singleton(NAME)
        .map(godot::obj::Gd::try_cast::<Rheo>)
    {
        engine.unregister_singleton(NAME);
        rheo.free();
    }
}
