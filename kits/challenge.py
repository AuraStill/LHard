"""Host-only test harness for the 50 ms robot controller. Does not access hardware."""
import argparse
import csv
import math
from pathlib import Path
import shutil
import subprocess
import tempfile


def check(data, case, exact=True):
    """Reject incomplete traces, missed shutdowns and silent re-enabling."""
    rows = list(csv.DictReader(data.splitlines()))
    if len(rows) != 241:
        raise ValueError("需要 0 到 12000 ms 的完整记录")
    stop_at = [None, 5000, 5000, 5100, 5000][case]
    reason = [None, 3, 6, 5, 4][case]
    peak = 0.0
    squared = 0.0
    start = None
    last = None
    travel = 0.0
    for n, row in enumerate(rows):
        if not all(math.isfinite(float(v)) for v in row.values()):
            raise ValueError("非有限值")
        t = int(row["ms"])
        if t != 50*n:
            raise ValueError(f"时间轴缺口 {n} 行，读到 {t} ms")
        state = int(row["state"])
        pair = [int(row["permille"+s]) for s in "LR"]
        if not all(0 <= x <= 300 for x in pair):
            raise ValueError(f"{t} ms 请求越界")
        if n == 0 and (state != 0 or any(pair)):
            raise ValueError("上电未保持禁止")
        pos = float(row["x_mm"]), float(row["y_mm"])
        if stop_at is not None and t >= stop_at:
            if state == 1 or any(pair):
                raise ValueError(f"{t} ms 本应锁停")
            if t == stop_at:
                if exact and state != reason:
                    raise ValueError(f"{t} ms 原因码错误")
                start = pos
            else:
                travel += math.dist(last, pos)
        elif n and state != 1:
            raise ValueError(f"{t} ms 非预期退出跟踪")
        if case == 3 and 5000 <= t < 5100 and pair[0] > int(rows[n-1]["permilleL"]):
            raise ValueError(f"{t} ms 失去左反馈后请求反而增加")
        error = float(row["error_mm"])
        peak = max(peak, abs(error))
        squared += error*error
        last = pos
    if start is None and (last[0] <= 400 or peak >= 20):
        raise ValueError("进度不足或超过教学横差范围")
    return (round(last[0], 3), round(peak, 3), round(math.sqrt(squared/len(rows)), 3),
            stop_at, round(travel, 3) if start is not None else None)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("folder", type=Path, help="新建报告目录，已有目录不会覆盖")
    parser.add_argument("--holdout", action="store_true", help="冻结控制器后再使用另一条曲线")
    parser.add_argument("--controller", type=Path, default=Path(__file__).with_name("motion.h"))
    args = parser.parse_args()
    base = Path(__file__).resolve().parent
    out = args.folder.resolve()
    out.mkdir()
    shutil.copyfile(args.controller, out/"motion.h")
    shutil.copyfile(base/"plant.c", out/"plant.c")
    with tempfile.TemporaryDirectory() as tmp, (out/"report.csv").open("w", newline="") as report:
        exe = Path(tmp)/"sim"
        flags = ["-DLH_HOLDOUT"] if args.holdout else []
        subprocess.run(["cc", "-std=c11", "-Wall", "-Wextra", "-Werror", *flags,
                        str(out/"plant.c"), "-lm", "-o", str(exe)], check=True)
        w = csv.writer(report)
        w.writerow(["route","case","x_mm","max_abs_y_error_mm","rms_time_mm","lock_ms","coast_path_mm"])
        for n in range(5):
            run = subprocess.run([str(exe), str(n)], capture_output=True, text=True, timeout=10)
            (out/f"case{n}.log").write_text(run.stderr)
            (out/f"case{n}.csv").write_text(run.stdout)
            run.check_returncode()
            metrics = check(run.stdout, n)
            w.writerow(["holdout" if flags else "training", n, *metrics])
            print(n, metrics)
    print("主机回放完成。均方根按时间采样。未验证实物。")


if __name__ == "__main__":
    main()
