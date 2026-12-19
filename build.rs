//! Pack the C oracle at build time. CSV remains the human-readable source of truth.
use std::{env, fs, path::PathBuf};

fn main() {
    const CSV: &str = "data/generated/first_frame.csv";
    println!("cargo:rerun-if-changed={CSV}");
    let mut table = Vec::with_capacity(1600 * 6);
    for (index, row) in fs::read_to_string(CSV).unwrap().lines().enumerate() {
        let mut fields = row
            .split(',')
            .map(|s| s.parse::<u8>().expect("controller byte"));
        // Check the mixed-radix address so a reordered CSV cannot silently change a lesson.
        let mut address = 0;
        for radix in [5, 5, 4, 4, 4] {
            let digit = fields.next().unwrap() as usize;
            assert!(digit < radix);
            address = address * radix + digit;
        }
        assert_eq!(index, address);
        table.extend(fields);
        assert_eq!(table.len(), (index + 1) * 6);
    }
    assert_eq!(table.len(), 1600 * 6);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("frames.bin"),
        table,
    )
    .unwrap();
}
