extends RefCounted
## Field probe (WT-031): fits the separable pressure filter of TQ-16 at start-up.
##
## Our own fit, written from the idea in the published Poisson filter papers (Rabbani and
## others, SCA 2020 and SIGGRAPH 2022; listed in research 13): the pressure that a fixed number
## of relaxation sweeps gives for one cell of divergence is a small 2D kernel, and its leading
## separable part can stand in for the sweeps. No code, weight or constant comes from anywhere
## else. The steps:
##   1. Run `sweeps` Jacobi sweeps of "laplacian(p) = d" for a single cell of divergence.
##   2. Crop the response to the filter's radius and flip its sign (it is negative everywhere).
##   3. Take the leading separable part a * a^T by power iteration (the kernel is symmetric).
##   4. Pick the gain. For one wavelength k of a 64 x 64 grid the step removes the share
##      x(k) = gain * A(k) * L(k) of the residual, so the gain that leaves the least residual on
##      average is sum(A L) / sum((A L)^2). But the projection runs in the same step and the
##      divergence a step leaves behind stays in the velocity, so pressure and velocity form a
##      loop: with state (divergence, last pressure) the loop's matrix has trace 1 + leak - 2x
##      and determinant leak - x, and it is stable only while 0 < x < 2 (1 + leak) / 3, which is
##      4/3 without a leak (our own derivation; WT-031 saw the uncapped step, whose largest x
##      is 1.3 to 1.6, blow up). The gain is therefore capped so that the largest x is `cap`
##      (1 by default: no wavelength is ever over-corrected).
## The result reports the mean and the worst share left per step, and the largest x.

const MAX_RADIUS := 7


## Returns { taps: 8 floats (centre first), gain, mean_factor, worst_factor, largest_x, radius,
## sweeps }.
static func fit(radius: int, sweeps: int, cap := 1.0) -> Dictionary:
	radius = clampi(radius, 1, MAX_RADIUS)
	var kernel := _response(radius, sweeps)
	var a := _leading_vector(kernel, 2 * radius + 1)
	var spectrum := _gain(a, radius, cap)
	var taps := PackedFloat32Array()
	taps.resize(8)
	for i in radius + 1:
		taps[i] = a[radius + i]
	return {
		"taps": taps,
		"gain": spectrum.gain,
		"mean_factor": spectrum.mean,
		"worst_factor": spectrum.worst,
		"largest_x": spectrum.largest,
		"radius": radius,
		"sweeps": sweeps,
	}


## Minus the pressure after `sweeps` Jacobi sweeps for one cell of divergence, cropped to
## (2 radius + 1)^2, row-major.
static func _response(radius: int, sweeps: int) -> PackedFloat64Array:
	var half := sweeps + 1
	var size := 2 * half + 1
	var p := PackedFloat64Array()
	p.resize(size * size)
	var next := p.duplicate()
	for sweep in sweeps:
		for y in range(1, size - 1):
			for x in range(1, size - 1):
				var i := y * size + x
				var d := 1.0 if (x == half and y == half) else 0.0
				next[i] = 0.25 * (p[i - 1] + p[i + 1] + p[i - size] + p[i + size] - d)
		var swap := p
		p = next
		next = swap
	var side := 2 * radius + 1
	var out := PackedFloat64Array()
	out.resize(side * side)
	for y in side:
		for x in side:
			var sx := half - radius + x
			var sy := half - radius + y
			if sx >= 0 and sx < size and sy >= 0 and sy < size:
				out[y * side + x] = -p[sy * size + sx]
	return out


## The vector a with a * a^T closest to the symmetric kernel (its top singular pair).
static func _leading_vector(kernel: PackedFloat64Array, side: int) -> PackedFloat64Array:
	var v := PackedFloat64Array()
	v.resize(side)
	v.fill(1.0)
	var sigma := 0.0
	for iteration in 200:
		var w := PackedFloat64Array()
		w.resize(side)
		for y in side:
			var sum := 0.0
			for x in side:
				sum += kernel[y * side + x] * v[x]
			w[y] = sum
		var norm := 0.0
		for y in side:
			norm += w[y] * w[y]
		norm = sqrt(norm)
		sigma = norm
		for y in side:
			v[y] = w[y] / norm
	var scale := sqrt(sigma)
	for y in side:
		v[y] *= scale
	return v


static func _gain(a: PackedFloat64Array, radius: int, cap: float) -> Dictionary:
	var n := 64
	var transfer := PackedFloat64Array()
	transfer.resize(n)
	for k in n:
		var w := TAU * k / n
		var sum := a[radius]
		for i in range(1, radius + 1):
			sum += 2.0 * a[radius + i] * cos(w * i)
		transfer[k] = sum
	var num := 0.0
	var den := 0.0
	var products := PackedFloat64Array()
	for ky in n:
		for kx in n:
			if kx == 0 and ky == 0:
				continue
			var lap := 4.0 - 2.0 * cos(TAU * kx / n) - 2.0 * cos(TAU * ky / n)
			var product := transfer[kx] * transfer[ky] * lap
			products.append(product)
			num += product
			den += product * product
	var largest := 0.0
	for product in products:
		largest = maxf(largest, product)
	var gain := minf(num / den, cap / largest)
	var mean := 0.0
	var worst := 0.0
	for product in products:
		var factor := absf(1.0 - gain * product)
		mean += factor * factor
		worst = maxf(worst, factor)
	return {
		"gain": gain,
		"mean": sqrt(mean / products.size()),
		"worst": worst,
		"largest": gain * largest,
	}
