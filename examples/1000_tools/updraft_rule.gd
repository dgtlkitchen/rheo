extends RefCounted
## A custom RheoPhysics rule (EX-1005): an updraft column that lifts bodies, slows their fall
## and turns them slowly about the column's axis.
##
## A rule is any object with this `step` method. RheoPhysics calls it once per step, after its
## own rules, with every registered body quantised to integers (RheoPhysics.STATE_INTS per body):
##   0 body id, 1 owner id, 2..4 position (mm), 5..7 velocity (mm per tick),
##   8..10 angular velocity (1/65536 turn per tick), 11 mass (g), 12..20 basis (Q16), 21 points.
## It returns impulses, RheoPhysics.IMPULSE_INTS per body it pushes:
##   body id, linear xyz (g·mm per tick), angular xyz (g·mm²·turn16 per tick).
## Integers only, so the rule gives the same result on every machine and physics engine. Integer
## division truncates toward zero, so values that can be negative go through `floor_div`.

## Gravity's pull in one tick, as a fraction: 9.8 m/s² is 9800 / 14400 mm per tick per tick.
const GRAVITY_NUM := 9_800
const GRAVITY_DEN := 14_400

## The column: centre (mm), radius (mm), top (mm).
@export var centre_x := 0
@export var centre_z := 0
@export var radius := 1_500
@export var top := 4_000
## Lift as a share of gravity, in percent: above 100 lifts, below 100 slows the fall.
@export var lift_percent := 115
## How much of the vertical speed is taken away each step, as 1 / damping.
@export var damping := 24
## Sideways push about the axis: the change of speed per step, in 1/1000 mm per tick for each
## metre from the axis.
@export var swirl := 12
## Pull toward the axis, in the same unit as `swirl`, so bodies circle instead of flying out.
@export var pull := 20


func step(
	_tick: int, states: PackedInt64Array, _proxies: PackedInt64Array, events: RheoEnvEvents
) -> PackedInt64Array:
	var out := PackedInt64Array()
	var size := RheoPhysics.STATE_INTS
	for i in range(0, states.size(), size):
		var dx := states[i + 2] - centre_x
		var y := states[i + 3]
		var dz := states[i + 4] - centre_z
		if dx * dx + dz * dz >= radius * radius or y >= top:
			continue
		var mass_g := states[i + 11]
		var vy := states[i + 6]
		var lift := floor_div(mass_g * GRAVITY_NUM * lift_percent, GRAVITY_DEN * 100)
		var brake := floor_div(-mass_g * vy, damping)
		# Perpendicular to the offset from the axis: (−dz, dx); g × mm × 1/1000 per metre.
		var push_x := floor_div((-dz * swirl - dx * pull) * mass_g, 1_000_000)
		var push_z := floor_div((dx * swirl - dz * pull) * mass_g, 1_000_000)
		out.append_array([states[i], push_x, lift + brake, push_z, 0, 0, 0])
	# A rule may also add its own events to the step's batch, with codes from 65536.
	if out.size() > 0 and events.count() == 0:
		events.push(
			RheoEnvEvents.GAME_KIND_FIRST, 0, 0, 0, out.size() / RheoPhysics.IMPULSE_INTS, 0
		)
	return out


## Floor division for any sign (spec §3 rule 2); `b` must be positive.
static func floor_div(a: int, b: int) -> int:
	return (a - posmod(a, b)) / b
