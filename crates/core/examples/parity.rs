//! Prints the same values as the Swift reference harness, for differential testing.
//!
//! Modes: `parity N`, `encode N`, `decode` (reads JSON lines) and `bench N`.

use std::io::BufRead;
use std::time::Instant;

use ssvl_core::*;

/// SplitMix64, identical to the generator in the Swift harness.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * ((self.next() >> 11) as f64 / 9_007_199_254_740_992.0)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let count = || args[2].parse::<u64>().expect("count");
    match args[1].as_str() {
        "parity" => parity(count()),
        "encode" => (0..count()).for_each(|seed| {
            let shortcuts = random_shortcuts(seed);
            println!(
                "{}\t{}",
                String::from_utf8_lossy(&encode_shortcuts(&shortcuts)),
                canonical(&shortcuts)
            );
        }),
        "decode" => std::io::stdin().lock().lines().for_each(|line| {
            let decoded = decode_shortcuts(line.expect("line").as_bytes());
            println!("{}", decoded.map_or("error".into(), |s| canonical(&s)));
        }),
        "bench" => bench(count()),
        other => panic!("unknown mode {other}"),
    }
}

fn random_shortcuts(seed: u64) -> Shortcuts {
    let mut rng = Rng(seed);
    let mut shortcuts = Shortcuts::new();
    for action in WindowAction::ALL {
        if !rng.next().is_multiple_of(4) {
            let key_code = (rng.next() % 128) as u32;
            shortcuts
                .insert(action, Shortcut { key_code, modifiers: ((rng.next() % 16) as u32) << 8 });
        }
    }
    shortcuts
}

fn canonical(shortcuts: &Shortcuts) -> String {
    WindowAction::ALL
        .map(|a| {
            shortcuts.get(&a).map_or("-".into(), |s| format!("{}:{}", s.key_code, s.modifiers))
        })
        .join(" ")
}

fn geometry(rng: &mut Rng) -> [Rect; 4] {
    let mut rect = |min_w, max_w, min_h, max_h| {
        let (x, y) = (rng.range(-4000.0, 4000.0), rng.range(-3000.0, 3000.0));
        Rect::new(x, y, rng.range(min_w, max_w), rng.range(min_h, max_h))
    };
    let (visible, current) = (rect(200.0, 6000.0, 200.0, 4000.0), rect(1.0, 7000.0, 1.0, 5000.0));
    let mut s = Settings::default();
    s.set_toggle(Toggle::CenterResizesWindow, !rng.next().is_multiple_of(3));
    s.center_mode = if rng.next().is_multiple_of(2) {
        CenterSizingMode::Absolute
    } else {
        CenterSizingMode::Relative
    };
    for field in CenterField::ALL {
        let absolute = matches!(field, CenterField::AbsoluteWidth | CenterField::AbsoluteHeight);
        let value = if absolute { rng.range(-100.0, 12000.0) } else { rng.range(-10.0, 130.0) };
        s.set_center_value(field, value);
    }
    let center = s.center_configuration();
    WindowAction::ALL.map(|a| target_frame(a, visible, current, &center))
}

fn parity(seeds: u64) {
    for seed in 0..seeds {
        let frames = geometry(&mut Rng(seed))
            .map(|r| [r.x, r.y, r.width, r.height].map(|v| format!("{:x}", v.to_bits())).join(","));
        println!("g {seed} {}", frames.join(";"));
    }
    for code in 0..140 {
        for bits in 0..16 {
            let s = Shortcut { key_code: code, modifiers: bits << 8 };
            let key = s.menu_key_equivalent().map_or("nil".into(), |c| format!("{:x}", c as u32));
            // NSEventModifierFlags bits, as produced by the app layer.
            let flags: u32 = [
                (modifiers::SHIFT, 17),
                (modifiers::CONTROL, 18),
                (modifiers::OPTION, 19),
                (modifiers::COMMAND, 20),
            ]
            .iter()
            .filter(|(m, _)| s.modifiers & m != 0)
            .map(|(_, bit)| 1 << bit)
            .sum();
            println!(
                "k {code} {bits} {} | {} | {key} {flags}",
                s.display_text(),
                s.spaced_display_text()
            );
        }
    }
    for l in Language::ALL {
        let raw = l.raw_value();
        Text::ALL[..41].iter().for_each(|k| println!("t {raw} {}", text(l, *k)));
        WindowError::ALL.iter().for_each(|e| println!("e {raw} {}", e.title(l)));
        for a in WindowAction::ALL {
            let glyph = a.overlay_glyph().replace('\n', "/");
            println!(
                "a {raw} {} {} {} {glyph} {}",
                a.raw_value(),
                a.id(),
                a.title(l),
                a.default_shortcut().display_text()
            );
        }
    }
}

fn bench(count: u64) {
    let center = Settings::default().center_configuration();
    let (mut rng, mut sum) = (Rng(7), 0.0);
    let start = Instant::now();
    for _ in 0..count {
        let (x, y) = (rng.range(-4000.0, 4000.0), rng.range(-3000.0, 3000.0));
        let visible = Rect::new(x, y, rng.range(200.0, 6000.0), rng.range(200.0, 4000.0));
        for action in WindowAction::ALL {
            let r = target_frame(action, visible, visible, &center);
            sum += r.x + r.y + r.width + r.height;
        }
    }
    println!("{} {sum:?}", start.elapsed().as_secs_f64() * 1e3);
}
