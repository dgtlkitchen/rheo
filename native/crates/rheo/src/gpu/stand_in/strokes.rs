//! The stand-in field's disturber: a short stroke on a circle, as segment buffers.

use bytemuck::{Pod, Zeroable};

/// `RheoSegments` of `segments.glslinc` with one segment.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Segments {
    pub(super) count: i32,
    reserved: [i32; 3],
    start: [f32; 2],
    end: [f32; 2],
    value: [f32; 4],
    radius: f32,
    tile: i32,
    reserved_tail: [i32; 2],
}

/// What a slot's disturber adds at a step: a short stroke on a circle, as three segment buffers
/// (the ripple's height, the push on the flow, the dye). Each slot has its own centre and its own
/// dye colour: red for slot 0, blue for slot 1.
pub fn disturber(slot: u32, steps_done: u32, cells: u32) -> [Segments; 3] {
    // Laid out for a 64² window and scaled to the window's size.
    let scale = f32::from(u16::try_from(cells).unwrap_or(64)) / 64.0;
    let angle = |step: u32| {
        f32::from(u16::try_from(step % 240).unwrap_or(0)) * (std::f32::consts::TAU / 240.0)
    };
    let centre = if slot == 0 {
        [22.0, 24.0]
    } else {
        [42.0, 40.0]
    };
    let point = |step: u32| {
        let a = angle(step);
        [
            scale * (centre[0] + 9.0 * a.cos()),
            scale * (centre[1] + 9.0 * a.sin()),
        ]
    };
    let (start, end) = (point(steps_done), point(steps_done + 1));
    let dye = if slot == 0 {
        [0.6, 0.0, 0.0, 0.6]
    } else {
        [0.0, 0.0, 0.6, 0.6]
    };
    let push = [
        4.0 * (end[0] - start[0]),
        4.0 * (end[1] - start[1]),
        0.0,
        0.0,
    ];
    [[0.5, 0.0, 0.0, 0.0], push, dye].map(|value| Segments {
        count: 1,
        start,
        end,
        value,
        radius: 2.5 * scale,
        ..Segments::default()
    })
}
