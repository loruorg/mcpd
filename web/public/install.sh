#!/bin/sh
# Installs the mcpd binary for Linux or macOS from its GitHub release.
#
#   curl -fsSL https://mcpd.sh/install.sh | sh
#
# MCPD_VERSION picks a release, such as 0.1.0. MCPD_INSTALL_DIR picks the folder.
# The archive is checked against the release's SHA256SUMS before anything is
# written outside a temporary folder.
set -eu

repo="https://github.com/loruorg/mcpd"

fail() {
  echo "mcpd: $1" >&2
  exit 1
}

need() {
  command -v "$1" >/dev/null 2>&1 || fail "$1 is needed and was not found"
}

need curl
need tar

case "$(uname -s)" in
  Linux) os="unknown-linux-musl" ;;
  Darwin) os="apple-darwin" ;;
  *) fail "there is no binary for $(uname -s). Use the container image: docker run -p 4317:4317 ghcr.io/loruorg/mcpd" ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch="x86_64" ;;
  arm64 | aarch64) arch="aarch64" ;;
  *) fail "there is no binary for $(uname -m). Build from source: $repo" ;;
esac
target="$arch-$os"

version="${MCPD_VERSION:-}"
if [ -z "$version" ]; then
  # /releases/latest redirects to the tag, so no API call and no rate limit.
  latest="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$repo/releases/latest")" ||
    fail "could not ask GitHub for the latest release"
  version="${latest##*/v}"
fi
version="${version#v}"

name="mcpd-$version-$target"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

echo "Downloading mcpd $version for $target"
curl -fsSL -o "$tmp/$name.tar.gz" "$repo/releases/download/v$version/$name.tar.gz" ||
  fail "release $version has no archive for $target"
curl -fsSL -o "$tmp/SHA256SUMS" "$repo/releases/download/v$version/SHA256SUMS" ||
  fail "release $version has no SHA256SUMS"

want="$(awk -v f="$name.tar.gz" '$2 == f || $2 == "*" f { print $1 }' "$tmp/SHA256SUMS")"
[ -n "$want" ] || fail "SHA256SUMS does not list $name.tar.gz"
if command -v sha256sum >/dev/null 2>&1; then
  got="$(sha256sum "$tmp/$name.tar.gz" | cut -d' ' -f1)"
else
  got="$(shasum -a 256 "$tmp/$name.tar.gz" | cut -d' ' -f1)"
fi
[ "$got" = "$want" ] || fail "the archive does not match its checksum, so nothing was installed"

tar -xzf "$tmp/$name.tar.gz" -C "$tmp"

dir="${MCPD_INSTALL_DIR:-}"
if [ -z "$dir" ]; then
  if [ -w /usr/local/bin ]; then dir=/usr/local/bin; else dir="$HOME/.local/bin"; fi
fi
mkdir -p "$dir"
install -m 0755 "$tmp/$name/mcpd" "$dir/mcpd"

echo "Installed $("$dir/mcpd" --version) in $dir"
case ":$PATH:" in
  *":$dir:"*) ;;
  *) echo "Add it to your PATH: export PATH=\"$dir:\$PATH\"" ;;
esac
echo "Try it with a sample run: mcpd demo"
