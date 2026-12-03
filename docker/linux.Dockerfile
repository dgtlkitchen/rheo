# syntax=docker/dockerfile:1.7
#
# Rheo's Linux GPU test image (TQ-21, WT-079): Ubuntu 24.04 on linux/amd64 (the CI architecture),
# Mesa's lavapipe software Vulkan driver, Xvfb, the pinned Godot 4.7.2 and Rust 1.100.0.
# It checks correctness only, never speed. Use it through docker/compose.yaml:
#
#   docker compose -f docker/compose.yaml run --rm linux-gpu-test            # compare
#   docker compose -f docker/compose.yaml run --rm linux-gpu-test --bless    # write *.lavapipe.png
#
# The repository is mounted read-only at /src and copied to /work inside the container, so the
# container never writes the host's .godot/ cache, target/ or libraries. Reports go to /out;
# with --bless, the lavapipe reference images are copied back to /refs.

FROM --platform=linux/amd64 ubuntu:24.04

ARG GODOT_VERSION=4.7.2
# SHA-512 of Godot_v4.7.2-stable_linux.x86_64.zip, from the release's SHA512-SUMS.txt
# (the same pin as .github/actions/setup-godot).
ARG GODOT_SHA512=9aa00f7a605200940bce3027a567b782f49bd8e940dd06ae9e987bd65aee1b1467edd56ed84fcdcbdd44354bf613bdbb4e5d2913e925850368e150c59ed54c65
ARG RUST_VERSION=1.100.0

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates curl unzip git git-lfs rsync build-essential pkg-config \
        xvfb xauth mesa-vulkan-drivers libvulkan1 vulkan-tools \
        libx11-6 libxcursor1 libxinerama1 libxrandr2 libxi6 libxext6 libxkbcommon0 \
        libgl1 libfontconfig1 libdbus-1-3 libudev1 libasound2t64 libpulse0 \
    && rm -rf /var/lib/apt/lists/*

# Rust: only the pinned toolchain, without the extra targets of rust-toolchain.toml.
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH RUSTUP_TOOLCHAIN=${RUST_VERSION}
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal \
        --default-toolchain ${RUST_VERSION} --no-modify-path

# Godot, checksum checked.
RUN curl -fsSL -o /tmp/godot.zip \
        "https://github.com/godotengine/godot-builds/releases/download/${GODOT_VERSION}-stable/Godot_v${GODOT_VERSION}-stable_linux.x86_64.zip" \
    && echo "${GODOT_SHA512}  /tmp/godot.zip" | sha512sum -c - \
    && mkdir -p /opt/godot \
    && unzip -q /tmp/godot.zip -d /opt/godot \
    && mv "/opt/godot/Godot_v${GODOT_VERSION}-stable_linux.x86_64" /opt/godot/godot \
    && rm /tmp/godot.zip
ENV GODOT=/opt/godot/godot

# Debug Draw 3D telemetry opt-out (addons/README.md) before any windowed run.
RUN mkdir -p /root/.config/godot \
    && printf '%s\n' '[gd_resource type="EditorSettings" format=3]' '' '[resource]' \
        'debug_draw_3d/settings/telemetry_state = 2' \
        > "/root/.config/godot/editor_settings-${GODOT_VERSION%.*}.tres"

# Force Mesa's lavapipe, whatever other Vulkan drivers exist.
ENV VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
ENV CARGO_TARGET_DIR=/cache/target

COPY --chmod=755 <<'EOF' /usr/local/bin/rheo-linux-gpu-test
#!/usr/bin/env bash
# Copy the read-only repository, build, and run the GPU tests on lavapipe under Xvfb.
# Arguments are passed on to `cargo xtask gpu-test` (for example --bless or --suite kernels).
set -euo pipefail
rsync -a --delete \
    --exclude /.godot --exclude /target --exclude /references --exclude /.agent_locks \
    --exclude /tests/itest/bin --exclude '/addons/rheo/bin/*/' \
    /src/ /work/
git config --global --add safe.directory /work
cd /work
echo "rheo-linux-gpu-test: $(vulkaninfo --summary 2>/dev/null | grep -m1 deviceName || echo 'vulkaninfo failed')"
cargo xtask build
mkdir -p /out
status=0
xvfb-run -a -s "-screen 0 1280x720x24" \
    cargo xtask locked gpu -- cargo xtask gpu-test --driver vulkan --out "/out/linux-$(date +%s).json" "$@" || status=$?
if [[ " $* " == *" --bless "* ]] && [ -d /refs ]; then
    cp -v tests/gpu/reference/*.lavapipe.png /refs/ || true
fi
exit "$status"
EOF

WORKDIR /work
ENTRYPOINT ["/usr/local/bin/rheo-linux-gpu-test"]
