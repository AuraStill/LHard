#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Darwin || $(uname -m) != arm64 ]]; then
  echo "Build this release on an Apple Silicon Mac" >&2
  exit 1
fi
mkdir -p dist target
stage=$(mktemp -d "$PWD/target/package.XXXXXX")
trap 'rm -rf "$stage"' EXIT
version=$(awk -F'"' '/^version = / {print $2; exit}' Cargo.toml)
series=${version%.*}
python3 scripts/curriculum.py
bash scripts/replay.sh
cargo build --release --locked
python3 scripts/notices.py
app="$stage/LHard.app"
dir="$app/Contents"
mkdir -p "$dir/MacOS" "$dir/Resources" target/LHard.iconset
cp target/release/lhard "$dir/MacOS/LHard"
lipo -verify_arch arm64 "$dir/MacOS/LHard"
cp LICENSE THIRD_PARTY_NOTICES.txt "$dir/Resources/"
for sz in 16 32 128 256 512; do
  sips -z $sz $sz assets/icon.png --out "target/LHard.iconset/icon_${sz}x${sz}.png" >/dev/null
  sips -z $((2*sz)) $((2*sz)) assets/icon.png --out "target/LHard.iconset/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns target/LHard.iconset -o "$dir/Resources/LHard.icns"
cat > "$dir/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>CFBundleName</key><string>LHard</string>
<key>CFBundleDisplayName</key><string>LHard</string>
<key>CFBundleExecutable</key><string>LHard</string>
<key>CFBundleIdentifier</key><string>studio.lhard.workbench</string>
<key>CFBundleVersion</key><string>7</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleIconFile</key><string>LHard</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleDevelopmentRegion</key><string>zh_CN</string>
<key>NSHighResolutionCapable</key><true/>
<key>LSApplicationCategoryType</key><string>public.app-category.education</string>
</dict></plist>
PLIST
plutil -lint "$dir/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" "$stage/LHard-macOS-arm64.zip"
"$dir/MacOS/LHard" --export-kits "$stage/LHard-工程包"
mkdir -p "$stage/LHard-教材"
for p in "$stage/LHard-工程包"/P*; do
  cp "$p/本阶段讲义-$series.md" "$stage/LHard-教材/$(basename "$p").md"
done
for folder in "$stage/LHard-教材" "$stage/LHard-工程包"; do
  cp -R README.md LICENSE 课程总表.md 逐课回放.md 屏幕审阅.md docs "$folder/"
  mkdir "$folder/vendor"
  cp vendor/README.md "$folder/vendor/"
done
(cd "$stage" && zip -qr LHard-books.zip LHard-教材 && zip -qr LHard-projects.zip LHard-工程包)
# Package the tracked source set only. No local build products or learner data.
python3 - "$stage/LHard-source.zip" <<'PYZIP'
from pathlib import Path
import subprocess, sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as bundle:
    if Path(".git").exists():
        names = subprocess.check_output(["git", "ls-files", "-z"]).decode().split("\0")
    else:
        # A source archive contains the same allow-list and needs no Git checkout.
        names = Path("source-files.txt").read_text().splitlines()
    names = sorted(set(filter(None, names)) - {"source-files.txt"})
    assert "build.rs" in names and "src/main.rs" in names
    for name in names:
        path = Path(name)
        if path.is_absolute() or ".." in path.parts or path.is_symlink():
            raise ValueError(name)
        path.resolve().relative_to(Path.cwd())
        bundle.write(name)
    bundle.writestr("source-files.txt", "\n".join(names)+"\n")
PYZIP
(cd "$stage" && shasum -a 256 LHard-*.zip >SHA256SUMS)
# Keep previous builds out of the new archive, even when a file was renamed.
if [[ -e dist/LHard.app ]]; then
  mv dist/LHard.app "$stage/previous.app"
fi
mv "$app" "$stage"/LHard-*.zip "$stage/SHA256SUMS" dist/
