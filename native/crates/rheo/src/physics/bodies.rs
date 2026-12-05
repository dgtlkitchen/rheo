//! Register and unregister bodies by RID with a stable id, an owner id and a proxy (spec §8.2).

use godot::builtin::{GString, PackedInt64Array, Rid};
use godot::prelude::godot_api;
use rheo_sim::rules::body::{MAX_PROXY_POINTS, POINT_INTS, Proxy, ProxyPoint};
use rheo_sim::rules::registry::{Entry, Registered};
use rheo_sim::units::{BodyId, Mm, Mm3, OwnerId};

use super::RheoPhysics;

/// Reads a packed proxy: [`POINT_INTS`] integers per point (offset xyz in mm, body space;
/// radius in mm; volume in mm³), at most [`MAX_PROXY_POINTS`] points.
///
/// # Errors
///
/// A message naming what is wrong.
pub fn proxy_from_ints(ints: &[i64]) -> Result<Proxy, String> {
    if !ints.len().is_multiple_of(POINT_INTS) {
        return Err(format!("a proxy has {POINT_INTS} integers per point"));
    }
    if ints.len() / POINT_INTS > MAX_PROXY_POINTS {
        return Err(format!("a proxy has at most {MAX_PROXY_POINTS} points"));
    }
    let (chunks, _) = ints.as_chunks::<POINT_INTS>();
    let points: Vec<ProxyPoint> = chunks
        .iter()
        .map(|&[x, y, z, radius, volume]| ProxyPoint {
            offset: [Mm(x), Mm(y), Mm(z)],
            radius: Mm(radius),
            volume: Mm3(volume),
        })
        .collect();
    Proxy::new(&points).map_err(|e| e.to_string())
}

/// An id from GDScript, 0..=`i32::MAX`, so it packs into an event's `i32`.
fn id_from(v: i64) -> Option<u32> {
    i32::try_from(v).ok().and_then(|v| u32::try_from(v).ok())
}

#[godot_api(secondary)]
impl RheoPhysics {
    /// Registers the physics body `rid` under the stable `body_id` with an opaque `owner_id`
    /// (both 0..=2147483647) and a proxy of up to 8 points, 5 integers each: offset xyz in mm
    /// (body space), radius in mm, volume in mm³. An empty proxy is allowed. Registering an id
    /// again replaces it; a RID may be registered under one id only, so it gets one impulse per
    /// step. Over the body cap the highest id is dropped (`dropped_bodies()`).
    /// Returns whether `body_id` is registered afterwards.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn register_body(
        &mut self,
        rid: Rid,
        body_id: i64,
        owner_id: i64,
        proxy: PackedInt64Array,
    ) -> bool {
        self.last_error = GString::new();
        let (Some(id), Some(owner)) = (id_from(body_id), id_from(owner_id)) else {
            self.fail("register_body: ids must be 0..=2147483647");
            return false;
        };
        if !rid.is_valid() {
            self.fail("register_body: invalid RID");
            return false;
        }
        let proxy = match proxy_from_ints(proxy.as_slice()) {
            Ok(p) => p,
            Err(e) => {
                self.fail(&format!("register_body: {e}"));
                return false;
            }
        };
        if let Some(other) = self
            .bodies
            .entries()
            .iter()
            .find(|e| e.payload == rid && e.id != BodyId(id))
        {
            self.fail(&format!(
                "register_body {id}: this RID is registered already as body {}",
                other.id.0
            ));
            return false;
        }
        let entry = Entry {
            id: BodyId(id),
            owner: OwnerId(owner),
            proxy,
            payload: rid,
        };
        match self.bodies.register(entry) {
            Registered::Dropped(dropped) => dropped != BodyId(id),
            Registered::Added | Registered::Replaced => true,
        }
    }

    /// Removes the body `body_id`. Call it before the body's RID is freed. Returns whether it was
    /// registered.
    #[func]
    fn unregister_body(&mut self, body_id: i64) -> bool {
        id_from(body_id).is_some_and(|id| self.bodies.unregister(BodyId(id)))
    }

    /// Removes every body.
    #[func]
    fn clear_bodies(&mut self) {
        self.bodies.clear();
    }

    /// The number of registered bodies.
    #[func]
    fn body_count(&self) -> i64 {
        i64::try_from(self.bodies.entries().len()).unwrap_or(i64::MAX)
    }

    /// Bodies the body cap dropped since the node was made.
    #[func]
    fn dropped_bodies(&self) -> i64 {
        i64::try_from(self.bodies.dropped()).unwrap_or(i64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::proxy_from_ints;

    #[test]
    fn proxies_parse_five_integers_per_point() {
        let proxy = proxy_from_ints(&[0, 100, 0, 50, 1_000, 1, 2, 3, 4, 5]);
        assert_eq!(proxy.map(|p| p.points().len()), Ok(2));
        assert!(proxy_from_ints(&[1, 2, 3]).is_err());
        assert!(proxy_from_ints(&[0; 45]).is_err());
        assert!(proxy_from_ints(&[0, 0, 0, -1, 0]).is_err());
        assert_eq!(proxy_from_ints(&[]).map(|p| p.points().len()), Ok(0));
    }
}
