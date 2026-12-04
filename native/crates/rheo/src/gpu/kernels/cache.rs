//! A cache of prepared passes, for a module that runs the same passes every step.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use godot::builtin::Rid;

use super::{Kernel, Prepared};
use crate::gpu::GpuError;
use crate::gpu::dispatch::{How, TileTable};
use crate::gpu::driver::Frame;

/// A prepared pass is found by its kernel, its version, its tile table and the RIDs it binds:
/// plain numbers, so a lookup allocates nothing.
type PassKey = (Kernel, &'static str, [u64; 8]);

/// Prepared passes, made on first use and kept. Drop it before the textures and buffers its
/// passes bind; when one of those is made again, start a new cache.
#[derive(Debug, Default)]
pub struct PassCache(BTreeMap<PassKey, Prepared>);

impl PassCache {
    /// Runs one kernel pass over `table`: `rids` are bindings 1 and up (at most 7), `push` the
    /// kernel's push constants. The group counts are arguments of the call; use
    /// [`run_how`](Self::run_how) for an indirect dispatch.
    ///
    /// # Errors
    /// Returns a [`GpuError`] when the pass cannot be prepared: an unknown version, a wrong
    /// number of bindings, or a uniform set the device refuses.
    pub fn run(
        &mut self,
        frame: &mut Frame<'_>,
        table: &TileTable,
        kernel: Kernel,
        version: &'static str,
        rids: &[Rid],
        push: &[u8],
    ) -> Result<(), GpuError> {
        self.run_how(frame, table, (kernel, version), rids, push, How::Direct)
    }

    /// The same, dispatched as `how` says: an atlas reads its group counts from the tile table.
    ///
    /// # Errors
    /// As [`run`](Self::run).
    pub fn run_how(
        &mut self,
        frame: &mut Frame<'_>,
        table: &TileTable,
        (kernel, version): (Kernel, &'static str),
        rids: &[Rid],
        push: &[u8],
        how: How,
    ) -> Result<(), GpuError> {
        if rids.len() > 7 {
            return Err(GpuError::new(format!(
                "{} binds {} textures and buffers; a cached pass holds at most 7",
                kernel.name(),
                rids.len()
            )));
        }
        let mut ids = [table.rid().to_u64(); 8];
        for (id, rid) in ids.iter_mut().skip(1).zip(rids) {
            *id = rid.to_u64();
        }
        for id in ids.iter_mut().skip(1 + rids.len()) {
            *id = 0;
        }
        let prepared = match self.0.entry((kernel, version, ids)) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(
                frame
                    .library
                    .prepare(frame.gpu, kernel, version, table, rids)?,
            ),
        };
        frame.run(prepared, push, table, how);
        Ok(())
    }
}
