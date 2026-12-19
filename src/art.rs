use gpui::*;
use std::borrow::Cow;

pub struct Art;
pub const SPRITES: [&str; 9] = [
    "0.png", "1.png", "2.png", "3.png", "4.png", "5.png", "6.png", "7.png", "8.png",
];
const ICONS: [&[u8]; 9] = [
    include_bytes!("../assets/stage0.png"),
    include_bytes!("../assets/stage1.png"),
    include_bytes!("../assets/stage2.png"),
    include_bytes!("../assets/stage3.png"),
    include_bytes!("../assets/stage4.png"),
    include_bytes!("../assets/stage5.png"),
    include_bytes!("../assets/stage6.png"),
    include_bytes!("../assets/stage7.png"),
    include_bytes!("../assets/stage8.png"),
];
impl AssetSource for Art {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if path == "bench.png" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../assets/bench.png"))));
        }
        if let Some(i) = SPRITES.iter().position(|s| *s == path) {
            return Ok(Some(Cow::Borrowed(ICONS[i])));
        }
        let shape = match path {
            "home" => "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
            "map" => "M3 5l6-2 6 3 6-2v15l-6 2-6-3-6 2zM9 3v15m6-12v15",
            "lab" => "M9 3h6m-5 0v7l-6 9q-1 2 2 2h12q3 0 2-2l-6-9V3M8 14h8",
            "cube" => "M12 2L3 7v10l9 5 9-5V7zM3 7l9 5 9-5M12 12v10M7.5 4.5l9 5",
            "review" => "M3 5v6h6M3 11a9 9 0 1 1 2 7M12 7v6l4 2",
            "book" => "M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14",
            "note" => "M17 4H5Q3 4 3 6v13q0 2 2 2h13q2 0 2-2v-8M10 11l9-9 3 3-9 9-4 1z",
            "settings" => {
                "M4 7h10m4 0h3M4 17h3m4 0h10M18 7a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0M11 17a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0"
            }
            "chip" => {
                "M4 4h16v16H4z M7 1v3m5-3v3m5-3v3M7 20v3m5-3v3m5-3v3M1 7h3m-3 5h3m-3 5h3M20 7h3m-3 5h3m-3 5h3M8 9l3 3-3 3m5 0h3"
            }
            "clock" => "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M12 7v5l3 2",
            "arrow" => "M4 12h16m-7-7 7 7-7 7",
            "back" => "M20 12H4m7-7-7 7 7 7",
            "chev" => "M9 6l6 6-6 6",
            "open" => "M5 19L19 5M6 5h13v13",
            "wave" => "M2 12h5l3-9 4 18 3-9h5",
            "check" => "M4 12l5 5L20 6",
            "star" => "M12 2l3 6 7 1-5 5 1 7-6-3-6 3 1-7-5-5 7-1z",
            "folder" => "M2 5h8l2 3h10v12H2z",
            "palette" => {
                "M12 3a9 9 0 1 0 0 18q3 0 2-3t3-3q5 0 4-5t-9-7M7 10h1M11 7h1M16 9h1M7 15h1"
            }
            "save" => "M4 3h12l4 4v14H4z M8 3v6h7V3 M8 21v-7h8v7",
            "play" => "M6 4l13 8-13 8z",
            "route" => {
                "M5 8a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5M19 21a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5M8 5.5h8q5 0 5 3T16 12H8q-5 0-5 3t5 3.5h8"
            }
            "bolt" => "M14 2L4 14h7l-1 8 10-13h-7z",
            "terminal" => "M4 6l6 6-6 6m9 0h7",
            "brand" => {
                let mut logo = String::new();
                for (n, ch) in [
                    [24, 24, 24, 24, 24, 24, 31],
                    [17, 17, 17, 31, 17, 17, 17],
                    [0, 0, 14, 1, 15, 17, 15],
                    [0, 0, 22, 25, 16, 16, 16],
                    [1, 1, 15, 17, 17, 17, 15],
                ]
                .iter()
                .enumerate()
                {
                    for (y, bits) in ch.iter().enumerate() {
                        for x in 0..5 {
                            if bits & (16 >> x) != 0 {
                                logo.push_str(&format!("M{} {y}h1v1h-1z", n * 6 + x));
                            }
                        }
                    }
                }
                return Ok(Some(Cow::Owned(format!(r#"<svg width="29" height="7" xmlns="http://www.w3.org/2000/svg"><path d="{logo}" fill="white"/></svg>"#).into_bytes())));
            }
            _ => return Ok(None),
        };
        let fill = if path == "play" { "white" } else { "none" };
        Ok(Some(Cow::Owned(format!(r#"<svg width="24" height="24" xmlns="http://www.w3.org/2000/svg"><path d="{shape}" stroke="white" fill="{fill}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"#).into_bytes())))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
