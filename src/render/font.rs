const GLYPH_WIDTH: usize = 5;
pub const GLYPH_HEIGHT: usize = 7;
const GLYPH_SPACING: usize = 1;

const GLYPHS: [[u8; 7]; 128] = {
    let mut table = [[0u8; 7]; 128];
    table[b'0' as usize] = [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110];
    table[b'1' as usize] = [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110];
    table[b'2' as usize] = [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111];
    table[b'3' as usize] = [0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110];
    table[b'4' as usize] = [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010];
    table[b'5' as usize] = [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110];
    table[b'6' as usize] = [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110];
    table[b'7' as usize] = [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000];
    table[b'8' as usize] = [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110];
    table[b'9' as usize] = [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100];
    table[b':' as usize] = [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000];
    table[b'+' as usize] = [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000];
    table[b'-' as usize] = [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000];
    table[b' ' as usize] = [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000];
    table[b'A' as usize] = [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001];
    table[b'B' as usize] = [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110];
    table[b'C' as usize] = [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110];
    table[b'D' as usize] = [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110];
    table[b'E' as usize] = [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111];
    table[b'F' as usize] = [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000];
    table[b'G' as usize] = [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111];
    table[b'H' as usize] = [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001];
    table[b'I' as usize] = [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110];
    table[b'J' as usize] = [0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100];
    table[b'K' as usize] = [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001];
    table[b'L' as usize] = [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111];
    table[b'M' as usize] = [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001];
    table[b'N' as usize] = [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001];
    table[b'O' as usize] = [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110];
    table[b'P' as usize] = [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000];
    table[b'Q' as usize] = [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101];
    table[b'R' as usize] = [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001];
    table[b'S' as usize] = [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110];
    table[b'T' as usize] = [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100];
    table[b'U' as usize] = [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110];
    table[b'V' as usize] = [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100];
    table[b'W' as usize] = [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001];
    table[b'X' as usize] = [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001];
    table[b'Y' as usize] = [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100];
    table[b'Z' as usize] = [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111];
    table
};

fn glyph(c: char) -> [u8; 7] {
    GLYPHS.get(c as usize).copied().unwrap_or([0; 7])
}

pub fn text_width(text: &str, scale: usize) -> usize {
    if text.is_empty() {
        return 0;
    }

    return text.chars().count() * (GLYPH_WIDTH * scale + GLYPH_SPACING) - GLYPH_SPACING;
}

fn fill_rect(pixels: &mut [u8], width: usize, height: usize, x: usize, y: usize, w: usize, h: usize, colour: [u8; 3]) {
    for py in y..(y + h).min(height) {
        for px in x..(x + w).min(width) {
            let i = (py * width + px) * 3;
            pixels[i..i + 3].copy_from_slice(&colour)
        }
    }
}

pub fn draw_text(pixels: &mut [u8], width: usize, height: usize, x: usize, y: usize, text: &str, colour: [u8; 3], scale: usize) {
    let mut cursor = x;

    for c in text.to_uppercase().chars() {
        let glyph = glyph(c);

        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..GLYPH_WIDTH {
                // Rows are MSB-first: bit 4 is the leftmost pixel.
                if bits & (1 << (GLYPH_WIDTH - 1 - col)) != 0 {
                    fill_rect(pixels, width, height, cursor + col * scale, y + row * scale, scale, scale, colour);
                }
            }
        }
        cursor += GLYPH_WIDTH * scale + GLYPH_SPACING;
    }
}