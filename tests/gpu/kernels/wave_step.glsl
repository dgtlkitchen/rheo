#[compute]
#version 450

// Test-only kernel for the GPU bench (WT-079): one damped wave step on an n x n grid of floats.
// Edges are clamped: a cell outside the grid reads its nearest edge cell.
// next = damping * (2 * current - previous + c2 * (sum of the four neighbours - 4 * current))
// The CPU reference is `wave_steps_reference` in native/crates/rheo_itest/src/gpu/kernels.rs.
#include "res://addons/rheo/shaders/compute/include/common.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 0, std430) restrict readonly buffer Previous {
    float previous[];
};
layout(set = 0, binding = 1, std430) restrict readonly buffer Current {
    float current[];
};
layout(set = 0, binding = 2, std430) restrict writeonly buffer Next {
    float next[];
};

layout(push_constant, std430) uniform Params {
    uint n;
    float c2;
    float damping;
    uint pad;
} params;

float at(int x, int y) {
    int last = int(params.n) - 1;
    return current[uint(clamp(y, 0, last)) * params.n + uint(clamp(x, 0, last))];
}

void main() {
    uvec2 cell = gl_GlobalInvocationID.xy;
    if (cell.x >= params.n || cell.y >= params.n) {
        return;
    }
    int x = int(cell.x);
    int y = int(cell.y);
    uint i = cell.y * params.n + cell.x;
    float c = current[i];
    float sum = at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1);
    next[i] = params.damping * (2.0 * c - previous[i] + params.c2 * (sum - 4.0 * c));
}
