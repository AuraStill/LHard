fn alu(a: u8, b: u8, op: u8) -> (u8, bool) {
    let mut y = 0;
    let mut carry = u8::from(op == 1);
    for i in 0..4 {
        let x = (a >> i) & 1;
        let w = ((b >> i) & 1) ^ u8::from(op == 1);
        let bit = match op {
            0 | 1 => x ^ w ^ carry,
            2 => x & w,
            3 => x ^ w,
            _ => unreachable!(),
        };
        carry = (x & w) | (carry & (x ^ w));
        y |= bit << i;
    }
    (y, y == 0)
}
#[test]
fn exhaustive() {
    for op in 0..4 {
        for a in 0..16u8 {
            for b in 0..16u8 {
                let r = [a + b, a.wrapping_sub(b), a & b, a ^ b][op] & 15;
                assert_eq!(alu(a, b, op as u8), (r, r == 0), "op={op}, a={a}, b={b}");
            }
        }
    }
}
