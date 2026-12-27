#!/bin/sh
# Downloads Noto Sans CJK SC for rendering Chinese, Japanese and Korean text in visual tests.
# At 16 MB, the font is too large to keep in the repository. It is downloaded unmodified from
# a pinned commit of https://github.com/notofonts/noto-cjk and verified against its SHA-256.
# Licensed under the SIL Open Font License 1.1; see noto/OFL.txt.
set -eu

commit=165c01b46ea533872e002e0785ff17e44f6d97d8
url="https://raw.githubusercontent.com/notofonts/noto-cjk/$commit/Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf"
sha256=2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b
target="$(dirname "$0")/noto/NotoSansCJKsc-Regular.otf"

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    output=$(sha256sum "$1") || return 1
  else
    output=$(shasum -a 256 "$1") || return 1
  fi

  hash=${output%% *}
  [ "${#hash}" -eq 64 ] || return 1

  printf '%s\n' "$hash"
}

if [ -f "$target" ] && [ "$(sha256_of "$target")" = "$sha256" ]; then
  echo "$target is up to date."
  exit 0
fi

download="$target.download"
curl --fail --silent --show-error --location --retry 3 --output "$download" "$url"
actual=$(sha256_of "$download")

if [ "$actual" != "$sha256" ]; then
  rm -f "$download"
  echo "error: $url has SHA-256 $actual, not $sha256." >&2
  exit 1
fi

mv "$download" "$target"
echo "Downloaded $target."
