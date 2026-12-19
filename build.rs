//! Generate read-only lookup tables from the checked-in curriculum and C oracle.
use std::{env, fs, path::PathBuf};

fn main() {
    lesson_rows();
    controller();
}

/// Rust checks the lesson count and each row's width at compile time.
/// Format only string literals, so quotes, slashes and Unicode remain data.
fn lesson_rows() {
    const SOURCE: &str = "data/generated/lessons.txt";
    println!("cargo:rerun-if-changed={SOURCE}");
    let source = fs::read_to_string(SOURCE).unwrap();
    let rows: Vec<Vec<_>> = source
        .trim()
        .split("\n\n")
        .map(|block| block.lines().collect())
        .collect();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("lessons.rs"), format!("{rows:?}")).unwrap();
}

fn controller() {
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
