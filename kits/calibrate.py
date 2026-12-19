"""Inspect passive bench.c logs. Never write firmware or operate motors."""
import argparse
import csv
from pathlib import Path
from statistics import median

def read(path):
    rows = []
    with path.open(encoding="utf-8-sig") as source:
        for n, raw in enumerate(csv.reader(source), 1):
            try:
                t, l, r, a, b, _, _, dl, dr, reason, dt = map(int, raw)
            except ValueError:
                raise ValueError(f"{path.name} 第 {n} 行需要 bench.c 的 11 个整数字段") from None
            if t < 0 or not 45 <= dt <= 55 or (rows and not 45000 <= t - rows[-1][0] < 56000):
                raise ValueError(f"{path.name} 第 {n} 行时间断裂，重新导出连续窗口")
            if dl or dr or reason not in (2, 4):
                raise ValueError(f"{path.name} 第 {n} 行不是未标定且无输出的台架数据")
            if not (0 <= l <= 4095 and 0 <= r <= 4095 and abs(a) <= 500 and abs(b) <= 500):
                raise ValueError(f"{path.name} 第 {n} 行读数超出本模型范围")
            rows.append((t,l,r,a,b))
    if len(rows)<20:
        raise ValueError(f"{path.name} 不足 20 窗")
    return list(zip(*rows))

def inspect(white, black, roll, turns, distance):
    if not 1 <= turns <= 100 or not 50*turns <= distance <= 500*turns:
        raise ValueError("请核对整圈数与毫米距离，超出本模型范围")
    result=[]
    for i,side in enumerate(["左","右"],1):
        w, b = white[i], black[i]
        wm,bm=round(median(w)),round(median(b))
        gap = min(b)-max(w) if bm>wm else min(w)-max(b)
        if gap<=0 or abs(wm-bm)<400:
            raise ValueError(f"{side}侧黑白区间重叠或中位码相差不足 400，请重查高度与照明")
        if min(w+b)==0 or max(w+b)==4095:
            raise ValueError(f"{side}侧读数触及量程端点，先复核输入范围")
        counts=roll[i+2]
        ticks=sum(counts)/turns
        if min(counts)<0 or not 100<=ticks<=10000:
            raise ValueError(f"{side}侧方向或每圈计数不符，查 A、B 相和计数口径")
        result.append(f"{side}　白 {wm}　黑 {bm}　间隙 {gap} 码　每轮 {ticks:.2f} 次　每格 {distance/sum(counts):.4f} mm")
    return result

def demo(folder):
    folder.mkdir(parents=True,exist_ok=False)
    for name,code,count in [("white",1000,0),("black",3000,0),("roll",2000,10),("overlap",1020,0),("reverse",2000,-10)]:
        with (folder/(name+".csv")).open("w",newline="") as stream:
            writer=csv.writer(stream)
            for i in range(120):
                noise=(i%5-2)*10
                writer.writerow([i*50000,code+noise,4000-code-noise,count,abs(count),0,0,0,0,2,50])

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder",type=Path)
    parser.add_argument("--demo",action="store_true")
    parser.add_argument("--turns",type=int)
    parser.add_argument("--distance-mm",type=int)
    args=parser.parse_args()
    try:
        if args.demo:
            demo(args.folder)
            print("合成数据，不是实测。两圈共 360 mm。")
            args.turns,args.distance_mm=2,360
        if args.turns is None or args.distance_mm is None:
            parser.error("实际数据要同时给出 --turns 和 --distance-mm")
        results=inspect(*(read(args.folder/(name+".csv")) for name in ("white","black","roll")),args.turns,args.distance_mm)
        print(*results,sep="\n")
        print("仅是标定候选。未验证整圈标记、打滑、转向、硬件保护或动力行为。")
    except (OSError,ValueError) as err:
        raise SystemExit(f"未通过　{err}") from None
