//! Timestamps: one `capture_timestamp` pair per module (WT-031), read one frame late for the
//! budget view (WT-047).
//!
//! A pair is `rheo:<group>:begin` and `rheo:<group>:end`, the names `cargo xtask bench --scene`
//! reads (WT-079). A timestamp costs GPU time itself (about 0.035 ms each through `MoltenVK`), so a
//! module gets one pair, captured only in a frame where it records a pass. Godot 4.7.2's Metal
//! driver reports every GPU time as 0 (E23).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use super::device::Gpu;

/// The GPU time of one pass group in one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupTime {
    /// The group, as in `rheo:<group>:begin`.
    pub group: String,
    /// Milliseconds between the group's two timestamps.
    pub ms: f64,
}

static LATEST: Mutex<(u64, Vec<GroupTime>)> = Mutex::new((0, Vec::new()));

/// Frames the render thread still reads timestamps for. Reading them means asking the device for
/// every timestamp of a frame, the engine's own included, so it is done only while someone looks.
static WANTED: AtomicU32 = AtomicU32::new(0);

/// Frames of reading that one [`request`] buys.
const WANTED_FRAMES: u32 = 240;

/// Asks the render thread to read the timestamps for the next frames. The budget view and
/// `RheoGpu.get_timestamps` call it whenever they look.
pub fn request() {
    WANTED.store(WANTED_FRAMES, Ordering::Relaxed);
}

/// Marks the start of a group on the device.
pub fn begin(gpu: &mut Gpu, group: &str) {
    gpu.rd().capture_timestamp(&format!("rheo:{group}:begin"));
}

/// Marks the end of a group on the device.
pub fn end(gpu: &mut Gpu, group: &str) {
    gpu.rd().capture_timestamp(&format!("rheo:{group}:end"));
}

/// Reads the pairs of the newest frame the device has reported and keeps them for [`latest`],
/// if someone asked ([`request`]). Render thread, once per frame, before the frame's own captures.
pub fn collect(gpu: &mut Gpu) {
    // One atomic step, so a request made at this moment is not overwritten.
    let counted = WANTED.try_update(Ordering::Relaxed, Ordering::Relaxed, |frames| {
        frames.checked_sub(1)
    });
    if counted.is_err() {
        return;
    }
    let rd = gpu.rd();
    let frame = rd.get_captured_timestamps_frame();
    let stamps: Vec<(String, u64)> = (0..rd.get_captured_timestamps_count())
        .map(|i| {
            (
                rd.get_captured_timestamp_name(i).to_string(),
                rd.get_captured_timestamp_gpu_time(i),
            )
        })
        .collect();
    let times = pair_up(&stamps);
    if let Ok(mut latest) = LATEST.lock()
        && (latest.0 != frame || !times.is_empty())
    {
        *latest = (frame, times);
    }
}

/// The frame the device last reported and its group times, in the order the groups began.
pub fn latest() -> (u64, Vec<GroupTime>) {
    LATEST
        .lock()
        .map_or_else(|_| (0, Vec::new()), |latest| latest.clone())
}

/// Matches `rheo:<group>:begin` with the next `rheo:<group>:end`. Times are in nanoseconds.
fn pair_up(stamps: &[(String, u64)]) -> Vec<GroupTime> {
    let mut times = Vec::new();
    for (index, (name, begin)) in stamps.iter().enumerate() {
        let Some(group) = name
            .strip_prefix("rheo:")
            .and_then(|rest| rest.strip_suffix(":begin"))
        else {
            continue;
        };
        let end_name = format!("rheo:{group}:end");
        if let Some((_, end)) = stamps[index + 1..]
            .iter()
            .find(|(name, _)| *name == end_name)
        {
            times.push(GroupTime {
                group: group.to_owned(),
                ms: nanoseconds_as_ms(end.saturating_sub(*begin)),
            });
        }
    }
    times
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a frame's GPU time in nanoseconds is far below 2^53"
)]
fn nanoseconds_as_ms(nanoseconds: u64) -> f64 {
    nanoseconds as f64 / 1.0e6
}

#[cfg(test)]
mod tests {
    use super::pair_up;

    #[test]
    fn pairs_are_matched_by_group() {
        let stamps = vec![
            ("Render Viewport".to_owned(), 5),
            ("rheo:field:begin".to_owned(), 1_000_000),
            ("rheo:clouds:begin".to_owned(), 1_500_000),
            ("rheo:field:end".to_owned(), 2_250_000),
            ("rheo:clouds:end".to_owned(), 1_700_000),
            ("rheo:gas:begin".to_owned(), 9),
        ];
        let times = pair_up(&stamps);
        assert_eq!(times.len(), 2);
        assert_eq!(times[0].group, "field");
        assert!((times[0].ms - 1.25).abs() < 1.0e-9);
        assert_eq!(times[1].group, "clouds");
        assert!((times[1].ms - 0.2).abs() < 1.0e-9);
    }
}
