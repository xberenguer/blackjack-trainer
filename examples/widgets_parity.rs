use stardust_blackjack::{
    assets::Sprite,
    canvas::{Canvas, WIDTH},
    render::Renderer,
    rules::Rules,
    widgets::{GOLD, Widgets},
};
use std::io::{self, BufRead};
const ITEMS: [&str; 14] = [
    "DOUBLE",
    "SPLIT",
    "SURRENDER",
    "Return to game",
    "Select wager",
    "Training",
    "Settings",
    "Table profile",
    "Shoe information",
    "Table rules",
    "Session totals",
    "Review cards",
    "Controls",
    "Color up & leave",
];
fn main() {
    let mut canvas = Canvas::default();
    let mut renderer = Renderer::default();
    let mut count = 0;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let f: Vec<_> = line.split_whitespace().collect();
        let mut widgets = Widgets {
            frame: &mut canvas,
            renderer: &mut renderer,
        };
        // The guide and cut position changed after the legacy capture. Verify
        // the actual marker at every historical cut input instead of using
        // its old image digest.
        if f[0] == "C" {
            let decks = f[1].parse().unwrap();
            let index = f[2].parse::<i32>().unwrap();
            let rules = Rules::default().with_decks(decks).unwrap();
            widgets.cut(rules, index as u8, false);
            let pack_cards = i32::from(decks) * 52;
            let margin = if decks == 1 { 10 } else { 52 };
            let cut = margin + (pack_cards - 2 * margin) * index / 16;
            let pack_width = 21 * 8 + Sprite::at(105).unwrap().width as i32;
            let center = 20 + (pack_width * cut + pack_cards / 2) / pack_cards;
            assert_eq!(canvas.pixels[33 * WIDTH + center as usize], GOLD);
            assert_ne!(canvas.pixels[33 * WIDTH + 20], GOLD);
            assert_ne!(canvas.pixels[33 * WIDTH + (20 + pack_width) as usize], GOLD);
            count += 1;
            continue;
        }
        match f[0] {
            "L" => {
                widgets.title("MENU", Some("v0.5.0-dev.1"), false);
                widgets.list(
                    &ITEMS[..f[1].parse::<usize>().unwrap()],
                    f[2].parse().unwrap(),
                    if f[3] == "1" {
                        Some("Optional aid; Guide defaults RC+TC")
                    } else {
                        None
                    },
                );
            }
            _ => unreachable!(),
        }
        let hash = canvas
            .pixels
            .iter()
            .flat_map(|p| p.to_le_bytes())
            .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
        assert_eq!(
            hash,
            f.last().unwrap().parse::<u32>().unwrap(),
            "Widget {line}"
        );
        count += 1;
    }
    println!("PASS Rust widgets: {count} cut marker geometry or menu frame checks");
}
