#!/usr/bin/env bash
set -euo pipefail

IMAGE_NAME="rust-vulkan-env"
CARGO_CACHE_DIR="${HOME}/.cache/humangl-cargo"

# Create persistent Cargo cache directories on the host so crates are not re-downloaded every run
mkdir -p "${CARGO_CACHE_DIR}/registry" "${CARGO_CACHE_DIR}/git"

# Check if the Podman image exists locally, and build it automatically if it is missing
if ! podman image exists "${IMAGE_NAME}"; then
    echo "[INFO] Image ${IMAGE_NAME} not found. Building it automatically..."
    podman build -t "${IMAGE_NAME}" -f podman/Containerfile .
fi

# Enable interactive TTY flags only when stdin/stdout are attached to a terminal
TTY_ARGS=()
if [ -t 0 ] && [ -t 1 ]; then
    TTY_ARGS=(-it)
fi

# --- Automatic display detection (X11 or Wayland) ---
GUI_ARGS=()
if [ "${XDG_SESSION_TYPE:-}" = "wayland" ] || [ -n "${WAYLAND_DISPLAY:-}" ]; then
    echo "[INFO] Graphical environment detected: Wayland"

    # Configuration for Wayland inside the container:
    # Set XDG_RUNTIME_DIR to /tmp and mount the host socket there so libwayland can find it.
    GUI_ARGS+=(
        -e "WINIT_UNIX_BACKEND=wayland"
        -e "WAYLAND_DISPLAY=${WAYLAND_DISPLAY}"
        -e "XDG_RUNTIME_DIR=/tmp"
    )
    if [ -n "${XDG_RUNTIME_DIR:-}" ] && [ -n "${WAYLAND_DISPLAY:-}" ]; then
        GUI_ARGS+=(-v "${XDG_RUNTIME_DIR}/${WAYLAND_DISPLAY}:/tmp/${WAYLAND_DISPLAY}:ro")
    fi
else
    echo "[INFO] Graphical environment detected: X11"

    # Grant local display access if xhost is available
    if command -v xhost >/dev/null 2>&1; then
        xhost +local: >/dev/null 2>&1 || true
    fi

    # Specific configuration for X11
    GUI_ARGS+=(
        -e "WINIT_UNIX_BACKEND=x11"
        -e "DISPLAY=${DISPLAY:-:0}"
        -v /tmp/.X11-unix:/tmp/.X11-unix:ro
    )

    # Mount Xauthority if it exists on the host
    if [ -f "${HOME}/.Xauthority" ]; then
        GUI_ARGS+=(
            -v "${HOME}/.Xauthority:/root/.Xauthority:ro"
            -e "XAUTHORITY=/root/.Xauthority"
        )
    fi
fi

# Run the container with the following configuration:
#   - Delete container on exit (--rm) and attach TTY if available
#   - Pass host GPU device (--device /dev/dri)
#   - Apply dynamic GUI arguments (X11 or Wayland based on host session)
#   - Mount persistent Cargo registry/git caches
#   - Mount current project folder (-v $(pwd):/app:z)
#   - Forward script arguments (e.g., cargo build, cargo run)
exec podman run --rm "${TTY_ARGS[@]}" \
    --device /dev/dri \
    "${GUI_ARGS[@]}" \
    -v "${CARGO_CACHE_DIR}/registry:/usr/local/cargo/registry:z" \
    -v "${CARGO_CACHE_DIR}/git:/usr/local/cargo/git:z" \
    -v "$(pwd):/app:z" \
    "${IMAGE_NAME}" \
    "$@"
