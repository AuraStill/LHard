"""Check single-sheet KiCad XML against independently written pin groups."""
import argparse
import csv
from pathlib import Path
from xml.etree import ElementTree as ET


def expected(board):
    names = {"indicator": ("指示板网络.csv", "indicator.csv"),
             "carrier": ("载板网络.csv", "nets.csv")}
    files = [Path(__file__).with_name(name) for name in names[board]]
    with next((p for p in files if p.exists()), files[0]).open(encoding="utf-8-sig") as src:
        rows = list(csv.DictReader(src))
    nets, seen = {}, set()
    for row in rows:
        name, pins = row["网络"], row["端点"].split()
        if not name or name in nets or len(set(pins)) < 2 or len(set(pins)) != len(pins) or seen.intersection(pins):
            raise ValueError(f"{name} 期望表有重复端点、重复网络或端点不足")
        nets[name] = set(pins)
        seen.update(pins)
    if not nets:
        raise ValueError("期望表为空")
    return nets


def compare(spec, root):
    used, actual, errors = set(), [], []
    for net in root.findall("./nets/net"):
        pins = [n.attrib["ref"]+"."+n.attrib["pin"] for n in net.findall("node")]
        group = set(pins)
        if len(group) != len(pins) or used & group:
            raise ValueError("导出的端点重复出现，请检查单页原理图和脚号")
        used.update(group)
        if len(group) > 1:
            actual.append(group)
    for name, group in spec.items():
        if group in actual:
            continue
        related = [g for g in actual if g & group]
        if len(related) > 1:
            errors.append(f"{name} 被拆成多网 " + " / ".join(str(sorted(g)) for g in related))
            continue
        near = related[0] if related else set()
        errors.append(f"{name}  缺少 {sorted(group-near)}  意外 {sorted(near-group)}")
    for group in actual:
        if not group & set.union(*spec.values()):
            errors.append(f"额外网络 {sorted(group)}")
    return errors


def fixture(groups):
    doc = ET.fromstring("<export><nets/></export>")
    for i, group in enumerate(groups):
        net = ET.SubElement(doc[0], "net", name=f"demo_{i}")
        for pin in sorted(group):
            r, p = pin.split(".")
            ET.SubElement(net, "node", ref=r, pin=p)
    return doc


def self_test(board):
    spec = expected(board)
    groups = list(spec.values())
    assert not compare(spec, fixture(groups))
    assert compare(spec, fixture(groups[1:]))
    assert compare(spec, fixture([groups[0] | groups[1]] + groups[2:]))
    a, b = ("D1.1", "D1.2") if board == "indicator" else ("J1.3", "J1.4")
    swapped = [{b if p == a else a if p == b else p for p in g} for g in groups]
    assert len(compare(spec, fixture(swapped))) == 2
    assert compare(spec, fixture([g-{a} for g in groups]))
    assert compare(spec, fixture(groups+[{"Z.1", "Z.2"}]))
    print(board, "通过 · 正例、缺网、合并、错接、漏脚、额外网络")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("xml", type=Path, nargs="?")
    parser.add_argument("--board", choices=["carrier", "indicator"], default="carrier")
    parser.add_argument("--test", action="store_true")
    args = parser.parse_args()
    if args.test:
        for b in ["indicator", "carrier"]:
            self_test(b)
    elif args.xml:
        errors = compare(expected(args.board), ET.parse(args.xml).getroot())
        if errors:
            raise SystemExit("\n".join(errors))
        print("已核对约定端点分组。还需检查器件、未用脚、封装、ERC、DRC 与供电。")
    else:
        parser.error("需要 XML 文件或 --test")
