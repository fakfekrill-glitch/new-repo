#!/usr/bin/env bash
set -euo pipefail
umask 022

TRUNK_VERSION="0.22.2"
TRUNK_ARCHIVE="trunk-x86_64-unknown-linux-musl.tar.gz"
TRUNK_BASE_URL="https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}"
WORK_DIR="$(mktemp -d)"
chmod 0700 "$WORK_DIR"
trap 'rm -rf "$WORK_DIR"' EXIT

if ! command -v rustup >/dev/null 2>&1; then
  echo "Memasang rustup..."
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "${WORK_DIR}/rustup-init.sh"
  sh "${WORK_DIR}/rustup-init.sh" -y --default-toolchain stable --profile minimal
fi

if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

rustup target add wasm32-unknown-unknown

if ! command -v trunk >/dev/null 2>&1; then
  echo "Memasang trunk v${TRUNK_VERSION}..."
  mkdir -p "$HOME/.local/bin"
  export PATH="$HOME/.local/bin:$PATH"
  if curl --proto '=https' --tlsv1.2 -fsSL "${TRUNK_BASE_URL}/${TRUNK_ARCHIVE}" -o "${WORK_DIR}/${TRUNK_ARCHIVE}" \
    && curl --proto '=https' --tlsv1.2 -fsSL "${TRUNK_BASE_URL}/${TRUNK_ARCHIVE}.sha256" -o "${WORK_DIR}/${TRUNK_ARCHIVE}.sha256"; then
    expected_sha="$(awk '{print $1}' "${WORK_DIR}/${TRUNK_ARCHIVE}.sha256")"
    if [[ "$expected_sha" =~ ^[0-9a-fA-F]{64}$ ]] \
      && printf '%s  %s\n' "$expected_sha" "${WORK_DIR}/${TRUNK_ARCHIVE}" | sha256sum -c -; then
      tar -xzf "${WORK_DIR}/${TRUNK_ARCHIVE}" -C "$HOME/.local/bin" trunk
      chmod 0755 "$HOME/.local/bin/trunk"
      if ! "$HOME/.local/bin/trunk" --version >/dev/null 2>&1; then
        echo "Binary trunk tidak kompatibel dengan libc runner, beralih ke cargo install --locked..."
        rm -f "$HOME/.local/bin/trunk"
        cargo install --locked trunk --version "${TRUNK_VERSION}"
      fi
    else
      echo "Verifikasi SHA-256 trunk gagal, beralih ke cargo install --locked..."
      cargo install --locked trunk --version "${TRUNK_VERSION}"
    fi
  else
    echo "Unduhan binary trunk gagal, beralih ke cargo install --locked..."
    cargo install --locked trunk --version "${TRUNK_VERSION}"
  fi
fi

echo "Menjalankan build release Trunk..."
trunk build --release --locked --skip-version-check

if ! command -v node >/dev/null 2>&1; then
  echo "node tidak ditemukan untuk menjalankan scripts/harden-dist.mjs" >&2
  exit 1
fi
echo "Mengekstrak bootstrap inline ke berkas eksternal ber-SRI..."
node scripts/harden-dist.mjs dist
