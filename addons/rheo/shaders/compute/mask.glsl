#[compute]
#version 450

// Rheo kernel "mask": what the other kernels need to know about each cell and its neighbours,
// packed into one texel (the bits are in include/layout.glslinc). It is the only kernel that reads
// the walls. It runs whenever the walls or the tile table change (gpu/walls.rs): in a follow
// window that is every step that shifts, because the obstacles stay fixed in the world.
// rheo-includes: 319649da4c36aa7f
#include "include/common.glslinc"
#include "include/layout.glslinc"

layout(local_size_x = RHEO_GROUP_SIZE, local_size_y = RHEO_GROUP_SIZE, local_size_z = 1) in;

layout(set = 0, binding = 1) uniform sampler2D walls;
layout(set = 0, binding = 2, r32ui) uniform restrict writeonly uimage2D target;

// A wall cell: an obstacle (walls.r above one half), or an outside cell of a closed tile.
bool rheo_wall(sampler2D walls, RheoTile tile, ivec2 cell) {
	if (rheo_outside(tile, cell)) {
		return tile.edge == RHEO_EDGE_CLOSED;
	}
	return texelFetch(walls, rheo_texel(tile, cell), 0).r > 0.5;
}

// A cell the pressure step solves.
bool rheo_solved(sampler2D walls, RheoTile tile, ivec2 cell) {
	return !rheo_outside(tile, cell) && !rheo_wall(walls, tile, cell);
}

// Whether the left (x) or lower (y) face of a cell is closed.
bool rheo_wall_face_x(sampler2D walls, RheoTile tile, ivec2 cell) {
	return rheo_wall(walls, tile, cell) || rheo_wall(walls, tile, cell - ivec2(1, 0));
}

bool rheo_wall_face_y(sampler2D walls, RheoTile tile, ivec2 cell) {
	return rheo_wall(walls, tile, cell) || rheo_wall(walls, tile, cell - ivec2(0, 1));
}

void main() {
	RheoTile tile = rheo_tile();
	ivec2 cell = rheo_cell();
	if (!rheo_in_tile(tile, cell)) {
		return;
	}
	uint mask = 0u;
	bool wall = rheo_wall(walls, tile, cell);
	bool outside = rheo_outside(tile, cell);
	if (!wall && !outside) {
		mask |= RHEO_MASK_SOLVED;
	}
	if (wall) {
		mask |= RHEO_MASK_WALL;
	}
	if (outside) {
		mask |= RHEO_MASK_OUTSIDE;
	}
	const ivec2 offsets[4] = ivec2[4](ivec2(-1, 0), ivec2(1, 0), ivec2(0, -1), ivec2(0, 1));
	for (int i = 0; i < 4; i++) {
		ivec2 neighbour = cell + offsets[i];
		if (!rheo_wall(walls, tile, neighbour)) {
			mask |= 1u << (RHEO_MASK_OPEN_SHIFT + i);
			if (!rheo_outside(tile, neighbour)) {
				mask |= 1u << (RHEO_MASK_READ_SHIFT + i);
			}
		}
	}
	if (rheo_wall_face_x(walls, tile, cell)) {
		mask |= RHEO_MASK_CLOSED_LEFT;
	}
	if (rheo_wall_face_y(walls, tile, cell)) {
		mask |= RHEO_MASK_CLOSED_LOWER;
	}
	if (rheo_wall_face_x(walls, tile, cell + ivec2(1, 0))) {
		mask |= RHEO_MASK_CLOSED_RIGHT;
	}
	if (rheo_wall_face_y(walls, tile, cell + ivec2(0, 1))) {
		mask |= RHEO_MASK_CLOSED_UPPER;
	}
	imageStore(target, rheo_texel(tile, cell), uvec4(mask, 0u, 0u, 0u));
}
