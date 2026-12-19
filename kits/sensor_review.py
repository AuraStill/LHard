"""Offline single-sheet KiCad XML exercise. Check only the published classroom pin contract."""
import argparse
from pathlib import Path
import xml.etree.ElementTree as ET
if Path(__file__).with_name("check_nets_v4.py").is_file():
    from check_nets_v4 import compare, expected, fixture
else:
    from check_nets import compare, expected, fixture


def sensor_board():
    # Independent of learner net names and exported XML.
    base = expected("carrier")
    if (base.get("ADC0") != {"U1.31", "J2.2"} or "J2.1" not in base.get("3V3", set())
            or "J2.3" not in base.get("AGND", set()) or base.get("KEY") != {"U1.19", "SW1.1"}):
        raise ValueError("请先恢复独立的《载板网络.csv》基线。不要把待查 XML 写回基线。")
    del base["ADC0"]
    base["3V3"].remove("J2.1")
    base["AGND"] = {"U1.33", "J3.3"}
    base["GND"].update(["J4.5", "SW2.2"])
    base.update({
        "左探头": {"U1.31", "J3.1"}, "右探头": {"U1.32", "J3.2"},
        "左编码 A": {"U1.14", "J4.1"}, "左编码 B": {"U1.15", "J4.2"},
        "右编码 A": {"U1.16", "J4.3"}, "右编码 B": {"U1.17", "J4.4"},
        "停止输入": {"U1.21", "SW2.1"},
    })
    pins = [pin for group in base.values() for pin in group]
    if len(set(pins)) != len(pins) or any(p.startswith("J2.") for p in pins):
        raise ValueError("基线中端点冲突，或旧接口未清除")
    return base


def review(spec, root):
    issues = compare(spec, root)
    # A one-pin dangling wire would otherwise be ignored by the generic net checker.
    for net in root.findall("./nets/net"):
        nodes = net.findall("node")
        for node in nodes:
            ref, pin = node.get("ref"), node.get("pin")
            if ref == "J2":
                issues.append("旧电位器接口 J2 仍出现在网络中")
            if ref == "U1" and pin in ("9", "10", "11", "12") and len(nodes) > 1:
                issues.append(f"无动力版本不允许 U1.{pin} 引出到其他端点")
    if any(c.get("ref") == "J2" for c in root.findall("./components/comp")):
        issues.append("物料里还有 J2，检查是否只移除了连线")
    return list(dict.fromkeys(issues))


def self_test():
    spec = sensor_board()
    cases = [
        ("原方案", fixture(spec.values()), True),
        ("电位器与左探头并接", fixture(dict(spec, 左探头=spec["左探头"] | {"J2.2"}).values()), False),
        ("探头换位", fixture(dict(spec, 左探头={"U1.31","J3.2"}, 右探头={"U1.32","J3.1"}).values()), False),
        ("漏了停止输入", fixture(v for k, v in spec.items() if k != "停止输入"), False),
        ("误引出动力控制脚", fixture([*spec.values(), {"U1.9","J5.1"}]), False),
        ("残留旧接头", fixture(spec.values()), False),
    ]
    ET.SubElement(ET.SubElement(cases[-1][1], "components"), "comp", ref="J2")
    for name, xml, ok in cases:
        issues = review(spec, xml)
        if (not issues) != ok:
            raise ValueError(f"自检失败 {name} {issues}")
        print(name, "符合端点表" if ok else "按预期拒绝", *issues, sep="　")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("xml", type=Path, nargs="?")
    parser.add_argument("--test", action="store_true")
    args = parser.parse_args()
    try:
        if args.test:
            self_test()
        elif args.xml:
            issues = review(sensor_board(), ET.parse(args.xml).getroot())
            if issues:
                raise SystemExit("\n".join(issues))
            print("符合这份端点表。仍须检查接头、常闭属性、额定值、机械、ERC、DRC 和实物。")
        else:
            parser.error("请给出 XML 路径或 --test")
    except (ValueError, ET.ParseError, OSError, KeyError) as exc:
        raise SystemExit(f"未通过　{exc}") from None
