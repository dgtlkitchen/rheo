#[compute]
#version 450

// Rheo kernel "cloud_accumulate": a stub until its task.
// rheo-includes: 2a5b5b46b82ff4aa
#include "include/common.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

void main() {
}
