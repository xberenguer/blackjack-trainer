//! Shared compact menu vocabulary and geometry for the 240×135 display.
use crate::{
    assets::Sprite,
    canvas::{Canvas, rgb},
    render::{Align, Renderer, TextStyle, text_height, text_width},
    rules::Rules,
    text::Text,
    training::Mode,
};
use core::fmt::Write;
pub const BG: u16 = rgb(7, 5, 30);
pub const PANEL: u16 = rgb(24, 19, 59);
pub const SELECT: u16 = rgb(44, 38, 83);
pub const LINE: u16 = rgb(61, 49, 98);
pub const GOLD: u16 = rgb(255, 255, 0);
pub const WHITE: u16 = rgb(255, 255, 255);
pub const MUTED: u16 = rgb(168, 155, 193);
/// Capitalize rendered choices without changing their semantic labels/IDs.
pub(crate) fn menu_label(source: &str) -> Text<128> {
    let mut label = Text::new();
    let mut end = source.len().min(128);
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    let _ = label.write_str(&source[..end]);
    label.make_ascii_uppercase();
    label
}
/// Choose once from the complete menu, including labels outside its viewport.
/// A fixed ascender/descender metric prevents short words changing font size.
pub(crate) fn menu_text_size(items: &[&str], maximum: u8, width: i32, height: i32) -> u8 {
    let mut size = maximum;
    while size > 9
        && (text_height("AgjQ$123", size, true) > height
            || items
                .iter()
                .any(|s| text_width(menu_label(s).as_str(), size, true) > width))
    {
        size -= 1;
    }
    size
}
/// Complete rows keep the selection visible; the next hidden choice gets a
/// separate partial preview. A scrolled list previews its first item at wrap.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MenuWindow {
    pub first: usize,
    pub rows: usize,
    pub wrap_hint: bool,
    pub preview: Option<usize>,
}
pub fn menu_window(count: usize, focus: usize, capacity: usize) -> MenuWindow {
    if count == 0 || capacity == 0 {
        return MenuWindow::default();
    }
    let focus = focus.min(count - 1);
    let rows = count.min(capacity);
    let first = focus.saturating_sub(rows - 1).min(count - rows);
    let wrap_hint = first > 0 && focus == count - 1;
    let preview = if first + rows < count {
        Some(first + rows)
    } else if wrap_hint {
        Some(0)
    } else {
        None
    };
    MenuWindow {
        first,
        rows,
        wrap_hint,
        preview,
    }
}
pub(crate) fn cut_mark_position(rules: Rules, index: u8, left: i32, right: i32) -> i32 {
    let total = rules.total_cards() as i32;
    let cards = rules.player_cut_position(index) as i32;
    left + ((right - left) * cards + total / 2) / total
}
pub const DARK: u16 = rgb(11, 8, 36);
pub struct Widgets<'a> {
    pub frame: &'a mut Canvas,
    pub renderer: &'a mut Renderer,
}
impl Widgets<'_> {
    pub fn label(&mut self, point: (i32, i32), text: &str, style: TextStyle) {
        self.renderer.text(self.frame, point, text, style);
    }
    pub fn title(&mut self, text: &str, subtitle: Option<&str>, felt: bool) {
        self.frame
            .clear(if felt { self.renderer.felt() } else { BG });
        let mut size = if subtitle.is_some() { 14 } else { 18 };
        while size > 12 && text_width(text, size, true) > 202 {
            size -= 1
        }
        self.label(
            (8, 1),
            text,
            TextStyle {
                size,
                bold: true,
                color: GOLD,
                align: Align::Left,
            },
        );
        if let Some(subtitle) = subtitle {
            self.label(
                (8, 19),
                subtitle,
                TextStyle {
                    size: 9,
                    bold: false,
                    color: MUTED,
                    align: Align::Left,
                },
            );
        }
    }
    pub fn footer(&mut self, text: &str) {
        self.frame.rect(0, 121, 240, 14, DARK);
        let mut size = 10;
        while size > 8 && text_width(text, size, false) > 232 {
            size -= 1;
        }
        self.label(
            (120, 124),
            text,
            TextStyle {
                size,
                bold: false,
                color: MUTED,
                align: Align::Center,
            },
        );
    }
    pub fn row(&mut self, y: i32, text: &str, selected: bool, enabled: bool) {
        self.row_at((8, y, 224), text, selected, enabled);
    }

    pub(crate) fn coach_choice(&mut self, x: i32, text: &str, selected: bool) {
        let size=menu_text_size(&["Use best action","Play my choice"],14,96,11);
        let label=menu_label(text);
        self.frame.round_rect((x,105,108,14),if selected {SELECT}else{PANEL},
            if selected {GOLD}else{LINE},if selected {2}else{1});
        self.label((x+54,105+(14-text_height(label.as_str(),size,true))/2),label.as_str(),
            TextStyle {size,bold:true,color:if selected {GOLD}else{WHITE},align:Align::Center});
    }

    pub fn row_at(
        &mut self,
        (x, y, width): (i32, i32, i32),
        text: &str,
        selected: bool,
        enabled: bool,
    ) {
        self.row_rect((x, y, width, 17), text, selected, enabled, None);
    }

    fn row_rect(
        &mut self,
        (x, y, width, height): (i32, i32, i32, i32),
        text: &str,
        selected: bool,
        enabled: bool,
        menu_size: Option<u8>,
    ) {
        let label = menu_label(text);
        let text = label.as_str();
        self.frame.round_rect(
            (x, y, width, height),
            if selected { SELECT } else { PANEL },
            if selected { GOLD } else { LINE },
            if selected { 2 } else { 1 },
        );
        let mut size = menu_size.unwrap_or(14);
        while menu_size.is_none()
            && size > 10
            && (text_width(text, size, true) > width - 12
                || text_height(text, size, true) > height - 3)
        {
            size -= 1
        }
        self.label(
            (
                if menu_size.is_some() {
                    x + 8
                } else {
                    x + width / 2
                },
                y + (height
                    - text_height(
                        if menu_size.is_some() {
                            "AgjQ$123"
                        } else {
                            text
                        },
                        size,
                        true,
                    ))
                    / 2,
            ),
            text,
            TextStyle {
                size,
                bold: true,
                color: if !enabled {
                    MUTED
                } else if selected {
                    GOLD
                } else {
                    WHITE
                },
                align: if menu_size.is_some() {
                    Align::Left
                } else {
                    Align::Center
                },
            },
        );
    }
    pub fn list(&mut self, items: &[&str], focus: usize, note: Option<&str>) {
        if items.is_empty() {
            self.footer("BLUE: BACK");
            return;
        }
        let visible = if note.is_some() { 4 } else { 5 };
        let pitch = if note.is_some() { 18 } else { 16 };
        let height = if note.is_some() { 17 } else { 16 };
        let size = menu_text_size(items, 14, 208, height - 4);
        let focus = focus.min(items.len() - 1);
        let window = menu_window(items.len(), focus, visible);
        let top = window.first;
        for (i, item) in items.iter().enumerate().skip(top).take(window.rows) {
            self.row_rect(
                (8, 30 + (i - top) as i32 * pitch, 224, height),
                item,
                focus == i,
                true,
                Some(size),
            );
        }
        if let Some(next) = window.preview {
            self.peek_at(
                items[next],
                if note.is_some() { 103 } else { 112 },
                if note.is_some() { 8 } else { 9 },
                window.wrap_hint,
            );
        }
        if note.is_none() && items.len() > visible {
            let height = 79;
            let thumb = (height * visible as i32 / items.len() as i32).max(12);
            let offset = (height - thumb) * top.min(items.len() - visible) as i32
                / (items.len() - visible) as i32;
            self.frame.rect(236, 30, 2, height, LINE);
            self.frame.rect(236, 30 + offset, 2, thumb, MUTED);
        }
        self.scroll(items.len(), top, note);
        self.footer("GREY: NEXT   BLUE: SELECT");
    }
    /// Dim, partially hidden next choice for custom four-row screens.
    pub fn peek(&mut self, next: &str) {
        self.peek_at(next, 112, 9, false);
    }
    fn peek_at(&mut self, next: &str, y: i32, height: i32, wrap: bool) {
        let next_label = menu_label(next);
        let next = next_label.as_str();
        let mut label = Text::<128>::new();
        if wrap {
            let _ = label.write_str("NEXT: ");
        }
        let _ = label.write_str(next);
        self.frame.rect(8, y, 224, height, PANEL);
        let mut size = 13;
        while size > 8 && text_width(label.as_str(), size, false) > 208 {
            size -= 1;
        }
        self.label(
            (16, y),
            label.as_str(),
            TextStyle {
                size,
                bold: false,
                color: MUTED,
                align: Align::Left,
            },
        );
        // The lower part of the next row disappears behind the viewport edge.
        // Blend toward the screen instead of adding a second opaque menu row.
        self.frame.rect(0, y + height, 240, 121 - y - height, BG);
        for row in 0..height {
            let fade = (48 + row * 18).min(192) as u8;
            for x in 8..232 {
                self.frame.blend(x, y + row, BG, fade);
            }
        }
    }
    /// Preserve explanatory notes in custom four-row viewports.
    pub fn scroll(&mut self, _count: usize, _top: usize, note: Option<&str>) {
        if let Some(note) = note {
            self.label(
                (120, 112),
                note,
                TextStyle {
                    size: 9,
                    bold: false,
                    color: MUTED,
                    align: Align::Center,
                },
            );
        }
    }
    pub fn cut(&mut self, rules: Rules, index: u8, choose_decks: bool) {
        self.title("CUT THE SHOE", None, true);
        let mut text = Text::<48>::new();
        let _ = write!(
            text,
            "{} {} - PLAYER CUT",
            rules.decks,
            if rules.decks == 1 { "DECK" } else { "DECKS" }
        );
        self.label(
            (120, 20),
            text.as_str(),
            TextStyle {
                size: 11,
                bold: true,
                color: WHITE,
                align: Align::Center,
            },
        );
        let left = 20;
        let last = left + 21 * 8;
        for x in (left..=last).step_by(8) {
            self.renderer.card(self.frame, (x, 36), None, true);
        }
        let right = last + Sprite::at(105).map_or(32, |sprite| sprite.width as i32);
        let x = cut_mark_position(rules, index, left, right);
        self.frame.rect(x, 34, 3, 54, GOLD);
        self.frame.rect(x - 3, 32, 9, 4, GOLD);
        self.label(
            (120, 99),
            "GREY: MOVE   BLUE: CUT",
            TextStyle {
                size: 12,
                bold: true,
                color: GOLD,
                align: Align::Center,
            },
        );
        if choose_decks {
            self.label(
                (120, 116),
                "HOLD BLUE: DECKS",
                TextStyle {
                    size: 9,
                    bold: false,
                    color: WHITE,
                    align: Align::Center,
                },
            );
        }
    }
    pub fn mode_footer(&mut self, mode: Mode) {
        self.frame.rect(0, 121, 240, 14, DARK);
        let mut text = Text::<24>::new();
        let _ = write!(text, "MODE: {}", mode.name());
        self.label(
            (120, 123),
            text.as_str(),
            TextStyle {
                size: 11,
                bold: true,
                color: GOLD,
                align: Align::Center,
            },
        );
    }
}

#[cfg(test)]
mod menu_typography_tests {
    use super::*;

    #[test]
    fn all_full_rows_use_one_left_aligned_font_even_when_the_longest_is_hidden() {
        let labels = [
            "Table",
            "Settings",
            "AgjQ$123",
            "Bet",
            "Back",
            "A long choice beyond this viewport",
        ];
        let size = menu_text_size(&labels, 14, 208, 12);
        assert!((9..=12).contains(&size));
        assert!(
            labels
                .iter()
                .all(|s| text_width(&s.to_ascii_uppercase(), size, true) <= 208)
        );
        assert!(text_height("AgjQ$123", size, true) <= 12);
        for focus in 0..labels.len() {
            let mut actual = Canvas::default();
            let mut renderer = Renderer::default();
            actual.clear(BG);
            Widgets {
                frame: &mut actual,
                renderer: &mut renderer,
            }
            .list(&labels, focus, None);
            let window = menu_window(labels.len(), focus, 5);
            for (row, i) in (window.first..window.first + window.rows).enumerate() {
                let y = 30 + row as i32 * 16;
                let mut expected = Canvas::default();
                expected.clear(if i == focus { SELECT } else { PANEL });
                renderer.text(
                    &mut expected,
                    (16, y + (16 - text_height("AgjQ$123", size, true)) / 2),
                    &labels[i].to_ascii_uppercase(),
                    TextStyle {
                        size,
                        bold: true,
                        color: if i == focus { GOLD } else { WHITE },
                        align: Align::Left,
                    },
                );
                // Borders are intentionally different; every interior glyph
                // must match the common font, fixed inset and vertical metric.
                for yy in y + 2..y + 14 {
                    let start = yy as usize * 240 + 16;
                    assert_eq!(
                        &actual.pixels[start..start + 208],
                        &expected.pixels[start..start + 208],
                        "focus {focus}, label {}",
                        labels[i]
                    );
                }
            }
        }
    }
}
