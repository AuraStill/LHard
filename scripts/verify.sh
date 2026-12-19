#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
mkdir -p target
dir=$(mktemp -d "$PWD/target/verify.XXXXXX")
trap 'rm -rf "$dir"' EXIT
(cd dist && shasum -a 256 -c SHA256SUMS)
for name in books projects source; do
  unzip -tq "dist/LHard-$name.zip"
  mkdir "$dir/$name"
  (cd "$dir/$name"; unzip -oq "$OLDPWD/dist/LHard-$name.zip")
done
ditto -xk dist/LHard-macOS-arm64.zip "$dir/app"
app="$dir/app/LHard.app"
codesign --verify --strict "$app"
version=$(awk -F'"' '/^version = / {print $2; exit}' Cargo.toml)
test "$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")" = "$version"
lipo -verify_arch arm64 "$app/Contents/MacOS/LHard"
cmp "$app/Contents/Resources/LICENSE" LICENSE
cmp "$app/Contents/Resources/THIRD_PARTY_NOTICES.txt" THIRD_PARTY_NOTICES.txt
file "$app/Contents/MacOS/LHard"
"$app/Contents/MacOS/LHard" --export-kits "$dir/rebuilt"
diff -r "$dir/source/src" src
diff -r "$dir/source/vendor" vendor
cmp "$dir/source/Cargo.toml" Cargo.toml
diff -r -x __pycache__ "$dir/source/kits" kits
cmp "$dir/source/build.rs" build.rs
cmp "$dir/source/Cargo.lock" Cargo.lock
cmp "$dir/source/THIRD_PARTY_NOTICES.txt" THIRD_PARTY_NOTICES.txt
for dep in gpui gpui_util metal block; do
  grep -qxF "Modified for LHard | vendor/$dep" THIRD_PARTY_NOTICES.txt
  test -s "$dir/source/vendor/$dep/Cargo.toml"
done
cmp "$dir/books/LHard-教材/vendor/README.md" vendor/README.md
cmp "$dir/projects/LHard-工程包/vendor/README.md" vendor/README.md
(cd "$dir/source"; python3 scripts/curriculum.py; bash scripts/replay.sh)
diff -r "$dir/source/data" data
cmp "$dir/source/课程总表.md" 课程总表.md
python3 - "$dir" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1])
rebuilt=p/'rebuilt'
books=list((p/'books').glob('*/P*.md'))
assert len(books)==len(list(rebuilt.iterdir()))==9
for f in rebuilt.rglob('*'):
 if f.is_file():
  assert f.read_bytes()==(p/'projects/LHard-工程包'/f.relative_to(rebuilt)).read_bytes(),f
texts=''
for file in books:
 assert file.read_bytes()==(rebuilt/file.stem/'本阶段讲义-0.7.md').read_bytes()
 texts+=file.read_text()
for k,count in [('**读图变式**',142),('**变式推理**',142),('### 读图',142),('### 盲测排错',142),('**排错复盘**',142),('### 独立练习',142),('**反推设计**',88),('**反推核对**',88)]:
 print(k,texts.count(k))
 assert texts.count(k)==count
assert len([r for r in Path('逐课回放.md').read_text().splitlines() if r.startswith('| 0')])==142
PY
cd "$dir"/rebuilt/P07*
python3 check_nets_v4.py --test
python3 -B sensor_review.py --test
cd "$dir"/rebuilt/P08*
cc -std=c11 -Wall -Wextra -Werror motion_test.c -o "$dir/test"
"$dir/test"
printf '#include "motion.h"\nint check(Drive*d,const Calibration*c,Frame f){return tick(d,c,f);}\n' |clang -I. -Wall -Wextra -Werror -std=c11 -O2 -target arm-none-eabi -mcpu=cortex-m0plus -mthumb -ffreestanding -c -x c -o "$dir/drive.o" -
cd v4
python3 challenge.py "$dir/train"
python3 challenge.py "$dir/hold" --holdout --controller motion.h
python3 -B - "$dir" <<'PY'
from pathlib import Path
from challenge import check
import sys
raw=(Path(sys.argv[1])/'train/case3.csv').read_text()
assert check(raw,3)[3]==5100
for alt in (raw.replace('5000,2198','5030,2198'),raw.replace('116,93,1','178,93,1'),raw.replace('0,0,5,57.305','3,0,5,57.305'),raw.split('5000,2198')[0]):
 try:check(alt,3)
 except ValueError as err:print('rejected:',err)
 else:raise ValueError('unrecognized fault')
PY

cc -std=c11 -Wall -Wextra -Werror frame.c -o "$dir/frame"
"$dir/frame" > "$dir/frame.csv"
cmp "$dir/frame.csv" "$dir/source/data/generated/first_frame.csv"
test "$(wc -l <"$dir/frame.csv" | tr -d ' ')" = 1600
grep '^3,1,1,1,0,' "$dir/frame.csv"
python3 calibrate.py "$dir/demo" --demo
python3 calibrate.py "$dir/demo" --turns 2 --distance-mm 360
for pair in 'overlap black' 'reverse roll'; do
  set -- $pair
  cp -r "$dir/demo" "$dir/$1"
  cp "$dir/$1/$1.csv" "$dir/$1/$2.csv"
  if python3 calibrate.py "$dir/$1" --turns 2 --distance-mm 360; then exit 1; fi
done
cd "$dir"/rebuilt/P04*
if command -v iverilog >/dev/null && command -v vvp >/dev/null; then
  for n in 1 3 4 5; do
    iverilog -g2012 -s tb -Ptb.N="$n" -o "$dir/tick" tick.sv
    vvp "$dir/tick"
  done
else
  echo "No Icarus Verilog in PATH, skipping optional SystemVerilog test"
fi
echo VALIDATED
