// Offline analysis only. No serial connection and no actuation.
// rustc --edition 2024 replay.rs -o replay && ./replay < samples.csv
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    seq: u32,
    us: u64,
    adc: u16,
}
fn parse(line: &str) -> Option<Frame> {
    let mut fields = line.split(',').map(str::trim);
    let f = Frame {
        seq: fields.next()?.parse().ok()?,
        us: fields.next()?.parse().ok()?,
        adc: fields.next()?.parse().ok()?,
    };
    (fields.next().is_none() && f.adc <= 4095).then_some(f)
}
fn compare(prev: Frame, next: Frame) -> String {
    let delta = next.seq.wrapping_sub(prev.seq);
    if next.us <= prev.us || delta == 0 || delta >= (1 << 31) {
        return "重复、乱序或重启，重新建立基线".into();
    }
    let us = next.us - prev.us;
    let mut s = format!("间隔 {us} μs，缺 {} 帧", delta - 1);
    // A teaching threshold chosen for this 10 Hz dataset, not a robot watchdog.
    if us > 150_000 {
        s.push_str("，间隔超限");
    }
    s
}
#[cfg(not(test))]
fn main() -> std::io::Result<()> {
    let mut prev = None;
    for (n, line) in std::io::stdin().lines().enumerate() {
        let Some(f) = parse(&line?) else {
            eprintln!("第 {} 行格式或范围异常", n + 1);
            continue;
        };
        let status = prev.map_or_else(|| "建立基线".into(), |p| compare(p, f));
        let edge = if matches!(f.adc, 0 | 4095) {
            "，量程边界"
        } else {
            ""
        };
        println!(
            "序号 {}，ADC {}，{:.4} V，{status}{edge}",
            f.seq,
            f.adc,
            f64::from(f.adc) * 3.3 / 4096.
        );
        prev = Some(f);
    }
    Ok(())
}
#[test]
fn validate_serial_samples() {
    for bad in ["", "1,2,4096", "1,2,-1", "1,2,3,4", "a,1,2"] {
        assert!(parse(bad).is_none());
    }
    let a = parse("4294967295, 100000, 0").unwrap();
    let b = parse("0, 200000, 4095").unwrap();
    let c = parse("4, 600000, 1234").unwrap();
    assert_eq!(compare(a, b), "间隔 100000 μs，缺 0 帧");
    assert_eq!(compare(b, c), "间隔 400000 μs，缺 3 帧，间隔超限");
    assert!(compare(c, b).contains("重启"));
    assert!(compare(b, b).contains("重复"));
}
