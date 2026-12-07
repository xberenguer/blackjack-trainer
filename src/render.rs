use crate::{
    assets::{Font, Sprite},
    canvas::{Canvas, HEIGHT, WIDTH, background_color, rgb},
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}
#[derive(Clone, Copy)]
pub struct TextStyle {
    pub size: u8,
    pub bold: bool,
    pub color: u16,
    pub align: Align,
}
#[derive(Clone, Copy)]
struct Bounds {
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
}
fn printable(c: u8) -> u8 {
    if (32..=126).contains(&c) { c } else { b'?' }
}
// Signed exact 26.6 nearest-even rounding, matching approved font placement.
fn nearest_even(fixed: i32) -> i32 {
    let q = fixed.div_euclid(64);
    let r = fixed.rem_euclid(64);
    q + i32::from(r > 32 || (r == 32 && q & 1 != 0))
}
fn bounds(text: &str, font: Font) -> Bounds {
    let mut b = Bounds {
        min_x: 0,
        min_y: 0,
        max_x: 1,
        max_y: 1,
    };
    let mut cursor = 0i32;
    let mut previous = 0;
    for ch in text.bytes().take_while(|c| *c != 0).map(printable) {
        cursor = cursor.saturating_add(font.kern(previous, ch));
        let g = font.glyph(ch);
        let x = nearest_even(cursor.saturating_add(g.bx * 64));
        b.min_x = b.min_x.min(x);
        b.min_y = b.min_y.min(g.by);
        b.max_x = b.max_x.max(x + g.width as i32);
        b.max_y = b.max_y.max(g.by + g.height as i32);
        cursor = cursor.saturating_add(g.advance);
        previous = ch;
    }
    b
}
pub fn text_width(text: &str, size: u8, bold: bool) -> i32 {
    Font::get(size, bold).map_or(1, |f| {
        let b = bounds(text, f);
        b.max_x - b.min_x
    })
}
pub fn text_height(text: &str, size: u8, bold: bool) -> i32 {
    Font::get(size, bold).map_or(1, |f| {
        let b = bounds(text, f);
        b.max_y - b.min_y
    })
}
// Guide-only 5x7 digits. A6 has a fully open upper-right side; an8 has
// two enclosed counters. Money, counts, card artwork and other fonts are untouched.
const TIP_DIGITS: [[u8;7];10] = [
 [14,17,17,17,17,17,14], [4,12,4,4,4,4,14],
 [14,17,1,2,4,8,31], [30,1,1,14,1,1,30],
 [2,6,10,18,31,2,2], [31,16,16,30,1,1,30],
 [14,16,16,30,17,17,14], [31,1,2,4,8,8,8],
 [14,17,17,14,17,17,14], [14,17,17,15,1,1,14],
];
#[inline(never)]
fn tip_metrics(font: Font, ch:u8)->(i32,i32,i32,i32,i32) {
 if ch.is_ascii_digit() {(0,-7,5,7,6*64)} else {
  let g=font.glyph(ch);(g.bx,g.by,g.width as i32,g.height as i32,g.advance)
 }
}
fn tip_bounds(text:&str,size:u8)->Bounds {
 let font=Font::get(size,false).unwrap();
 let mut b=Bounds{min_x:0,min_y:0,max_x:1,max_y:1};let mut cursor=0;let mut previous=0u8;
 for ch in text.bytes().map(printable) {
  if !ch.is_ascii_digit() && !previous.is_ascii_digit() {cursor+=font.kern(previous,ch);}
  let(bx,by,w,h,advance)=tip_metrics(font,ch);let x=nearest_even(cursor+bx*64);
  b.min_x=b.min_x.min(x);b.min_y=b.min_y.min(by);b.max_x=b.max_x.max(x+w);b.max_y=b.max_y.max(by+h);
  cursor+=advance;previous=ch;
 }
 b
}
pub fn guide_text_width(text:&str,size:u8)->i32 {let b=tip_bounds(text,size);b.max_x-b.min_x}
pub fn guide_text_height(text:&str,size:u8)->i32 {let b=tip_bounds(text,size);b.max_y-b.min_y}

pub const MAGENTA_CARD_BACK: u8 = 4;
pub const CARD_BACK_NAMES: [&str; 4] = ["Gold", "Red", "Blue", "Charcoal"];

/// Recolor only coloured ink. The cream paper, white border, lettering shapes
/// and lattice geometry stay exactly the same; face sprites never use this.
pub fn card_back_color(c: u16, choice: u8) -> u16 {
    if choice == 0 || choice > MAGENTA_CARD_BACK {
        return c;
    }
    let r = ((c >> 11) & 31) as u32 * 255 / 31;
    let g = ((c >> 5) & 63) as u32 * 255 / 63;
    let b = (c & 31) as u32 * 255 / 31;
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let chroma = hi - lo;
    if chroma * 100 < hi * 16 {
        return c;
    }
    match choice {
        1 => rgb(hi as u8, lo as u8, lo as u8),
        2 => rgb(lo as u8, (lo + chroma / 4) as u8, hi as u8),
        MAGENTA_CARD_BACK => {
            // Preserve the cream paper while matching the reference's magenta ink.
            if lo >= 190 {
                return c;
            }
            let highlight = (lo as i16 - 88).clamp(0, 100);
            let shade = (88 - lo as i16).max(0) / 2;
            rgb(
                (185 + 70 * highlight / 100 - shade) as u8,
                (33 + 209 * highlight / 100 - shade / 2) as u8,
                (189 + 33 * highlight / 100 - shade) as u8,
            )
        }
        _ => {
            // Retain tonal detail in the lattice while darkening its ink.
            let gray = ((54 * r + 183 * g + 19 * b) * 3 / 1024) as u8;
            rgb(gray, gray, gray)
        }
    }
}
pub struct Renderer {
    mask: [u8; WIDTH * 32],
    compact_background: u8,
    card_back: u8,
}
impl Renderer {
    pub const EMPTY: Self = Self {
        mask: [0; WIDTH * 32],
        compact_background: 1,
        card_back: 0,
    };
}
impl Default for Renderer {
    fn default() -> Self {
        Self::EMPTY
    }
}
impl Renderer {
    /// Select appearance before painting; changing felt never recolours art.
    pub fn set_appearance(&mut self, background: u8, card_back: u8) {
        self.compact_background = background;
        self.card_back = card_back;
    }
    pub fn felt(&self) -> u16 {
        background_color(self.compact_background)
    }
    pub fn text(
        &mut self,
        canvas: &mut Canvas,
        point: (i32, i32),
        text: &str,
        style: TextStyle,
    ) -> bool {
        self.text_clipped(canvas, point, text, style, None)
    }
    pub(crate) fn text_portrait(
        &mut self,
        canvas: &mut Canvas,
        point: (i32, i32),
        text: &str,
        style: TextStyle,
        clip: (i32, i32, i32, i32),
    ) -> bool {
        self.text_clipped(canvas, point, text, style, Some(clip))
    }
    fn text_clipped(
        &mut self,
        canvas: &mut Canvas,
        point: (i32, i32),
        text: &str,
        style: TextStyle,
        portrait_clip: Option<(i32, i32, i32, i32)>,
    ) -> bool {
        let Some(font) = Font::get(style.size, style.bold) else {
            return false;
        };
        let b = bounds(text, font);
        let (mut x, y) = point;
        let full_w = b.max_x - b.min_x;
        let full_h = b.max_y - b.min_y;
        x = x.saturating_sub(match style.align {
            Align::Left => 0,
            Align::Center => full_w / 2,
            Align::Right => full_w,
        });
        let (left, top, right, bottom) = if let Some((cx, cy, cw, ch)) = portrait_clip {
            (
                cx.max(0),
                cy.max(0),
                cx.saturating_add(cw).min(HEIGHT as i32),
                cy.saturating_add(ch).min(WIDTH as i32),
            )
        } else {
            (0, 0, WIDTH as i32, HEIGHT as i32)
        };
        let x0 = x.max(left);
        let y0 = y.max(top);
        let x1 = x.saturating_add(full_w).min(right);
        let y1 = y.saturating_add(full_h).min(bottom);
        let w = x1 - x0;
        let h = y1 - y0;
        if w <= 0 || h <= 0 || h > 32 {
            return true;
        }
        let (w, h) = (w as usize, h as usize);
        self.mask[..w * h].fill(0);
        let mut cursor = 0i32;
        let mut previous = 0;
        for ch in text.bytes().take_while(|c| *c != 0).map(printable) {
            cursor = cursor.saturating_add(font.kern(previous, ch));
            let g = font.glyph(ch);
            let gx = x + nearest_even(cursor.saturating_add(g.bx * 64)) - b.min_x;
            let gy = y + g.by - b.min_y;
            for j in 0..g.height {
                for i in 0..g.width {
                    let dx = gx + i as i32;
                    let dy = gy + j as i32;
                    if dx >= x0 && dx < x1 && dy >= y0 && dy < y1 {
                        let target = (dy - y0) as usize * w + (dx - x0) as usize;
                        self.mask[target] =
                            self.mask[target].max(font.alpha(g.offset + j * g.width + i));
                    }
                }
            }
            cursor = cursor.saturating_add(g.advance);
            previous = ch;
        }
        for j in 0..h {
            for i in 0..w {
                let px = x0 + i as i32;
                let py = y0 + j as i32;
                let (canvas_x, canvas_y) = if portrait_clip.is_some() {
                    (WIDTH as i32 - 1 - py, px)
                } else {
                    (px, py)
                };
                canvas.blend(canvas_x, canvas_y, style.color, self.mask[j * w + i]);
            }
        }
        true
    }
    /// Same text bank with purpose-drawn sharp tabular digits for tiny strategy tips.
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    pub fn guide_text(&mut self,canvas:&mut Canvas,point:(i32,i32),text:&str,size:u8,color:u16) {
        let font=Font::get(size,false).unwrap();let b=tip_bounds(text,size);
        let mut cursor=0;let mut previous=0u8;
        for ch in text.bytes().map(printable) {
            if !ch.is_ascii_digit() && !previous.is_ascii_digit() {cursor+=font.kern(previous,ch);}
            let(bx,by,w,h,advance)=tip_metrics(font,ch);
            let x=point.0+nearest_even(cursor+bx*64)-b.min_x;let y=point.1+by-b.min_y;
            if ch.is_ascii_digit() {
                for (row,&bits) in TIP_DIGITS[(ch-b'0')as usize].iter().enumerate() {
                    for col in 0..5 {if bits & (1<<(4-col))!=0 {canvas.pixel(x+col,y+row as i32,color);}}
                }
            } else {
                let g=font.glyph(ch);
                for row in 0..h {for col in 0..w {canvas.blend(x+col,y+row,color,font.alpha(g.offset+row as usize*g.width+col as usize));}}
            }
            cursor+=advance;previous=ch;
        }
    }
    pub fn sprite(
        &mut self,
        canvas: &mut Canvas,
        point: (i32, i32),
        sprite: Sprite,
        size: Option<(i32, i32)>,
    ) {
        self.sprite_with_back(canvas, point, sprite, size, false);
    }
    fn sprite_with_back(
        &mut self,
        canvas: &mut Canvas,
        point: (i32, i32),
        sprite: Sprite,
        size: Option<(i32, i32)>,
        back: bool,
    ) {
        let (x, y) = point;
        let (w, h) = size.unwrap_or((sprite.width as i32, sprite.height as i32));
        if w < 1 || h < 1 {
            return;
        }
        let i0 = 0.max(x.saturating_neg());
        let j0 = 0.max(y.saturating_neg());
        let i1 = w.min((WIDTH as i32).saturating_sub(x));
        let j1 = h.min((HEIGHT as i32).saturating_sub(y));
        for j in j0..j1 {
            let sy = (j as i64 * sprite.height as i64 / h as i64) as usize;
            for i in i0..i1 {
                let sx = (i as i64 * sprite.width as i64 / w as i64) as usize;
                if let Some((color, alpha)) = sprite.rgba565(sy * sprite.width + sx) {
                    canvas.blend(
                        x + i,
                        y + j,
                        if back {
                            card_back_color(color, self.card_back)
                        } else {
                            color
                        },
                        alpha,
                    );
                }
            }
        }
    }
    pub fn card(
        &mut self,
        canvas: &mut Canvas,
        point: (i32, i32),
        card: Option<crate::cards::Card>,
        small: bool,
    ) {
        let index = match card {
            Some(c) => c.id() as usize + if small { 52 } else { 0 },
            None => {
                if small {
                    105
                } else {
                    104
                }
            }
        };
        if let Some(sprite) = Sprite::at(index) {
            self.sprite_with_back(canvas, point, sprite, None, card.is_none())
        }
    }
    pub fn card_back(&mut self, canvas: &mut Canvas, point: (i32, i32), size: (i32, i32)) {
        if let Some(sprite) = Sprite::at(104) {
            self.sprite_with_back(canvas, point, sprite, Some(size), true);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::nearest_even;
    #[test]
    fn signed_half_pixel_ties_are_even() {
        for (q, expected) in [
            (-160, -2),
            (-96, -2),
            (-32, 0),
            (32, 0),
            (96, 2),
            (160, 2),
            (-33, -1),
            (-31, 0),
            (31, 0),
            (33, 1),
        ] {
            assert_eq!(nearest_even(q), expected)
        }
    }
}
