#!/bin/bash
# Recreate the five teaching traces from the standalone C controller.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
cc -std=c11 -Wall -Wextra -Werror kits/plant.c -lm -o target/lhard-plant
for n in 0 1 2 3 4; do
    target/lhard-plant "$n" >"target/trace-$n.csv" 2>"target/trace-$n.log"
    awk -F, 'NR>1 && $1>=4900 && $1<=5600' "target/trace-$n.csv"
done >target/traces.csv
cmp target/trace-3.csv kits/plant.csv
cc -std=c11 -DLH_HOLDOUT -Wall -Wextra -Werror kits/plant.c -lm -o target/lhard-holdout
target/lhard-holdout 0 >target/holdout.csv 2>target/holdout.log
awk -F, 'FNR>1 {print $1 "," $13 "," $14 "," $15}' target/trace-0.csv target/holdout.csv >target/routes.csv
cc -std=c11 -Wall -Wextra -Werror kits/frame.c -o target/lhard-frame
target/lhard-frame > target/first_frame.csv
# Preserve the mtime of unchanged inputs and only publish completed traces.
for name in traces routes first_frame; do
    dest="data/generated/$name.csv"
    cmp -s "target/$name.csv" "$dest" || cp "target/$name.csv" "$dest"
done
