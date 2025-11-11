use typst_assets::fonts;

use rusttype::{Font, Scale, point};

fn make(c: char, font_data: &[u8]) -> [[char; 64]; 32] {
    let font = Font::try_from_bytes(font_data).expect("Error constructing Font");

    // The font size to use
    let scale = Scale { x: 64.0, y: 32.0 };

    let v_metrics = font.v_metrics(scale);
    // println!("v_metrics {v_metrics:?}");

    let mut data = [[' '; 64]; 32];
    let cursor = point(0.0, v_metrics.ascent);
    let glyph = font.glyph(c);
    let scaled = glyph.scaled(scale);
    let glyph = scaled.positioned(cursor);
    if let Some(bounding_box) = glyph.pixel_bounding_box() {
        // Draw the glyph into the image per-pixel by using the draw closure
        glyph.draw(|x, y, v| {
            let x = x as i32 + bounding_box.min.x + 1;
            let y = y as i32 + bounding_box.min.y;
            if x >= 0 && y >= 0 && x < 64 && y < 32 {
                let x = x as usize;
                let y = y as usize;
                let print = if v >= 0.5 {
                    '@'
                } else if v >= 0.25 {
                    '$'
                } else if v >= 0.125 {
                    '+'
                } else {
                    ' '
                };
                data[y][x] = print;
            } else {
                println!("Out of bounds: ({}, {}) limit (64, 32)", x, y,);
            }
        });
    }
    data
}

fn test(data: &[u8]) {
    use ttf_parser::{Face, name_id};

    let face = Face::parse(data, 0).unwrap();
    let names = face.names();

    let full_name = names
        .get(name_id::FULL_NAME)
        .map(|x| x.name)
        .unwrap_or(b"?");
    let font = Font::try_from_bytes(data).unwrap();
    println!(
        "{} size {:.3}MB count {}",
        String::from_utf8_lossy(full_name),
        data.len() as f32 / 1000000.0,
        font.glyph_count(),
    );
    let mut skip = false;
    'one_font: for font_size in [12, 30, 32, 60] {
        let mut last_width = -1.0;
        for c in ascii_printable() {
            let g = font.glyph(c);
            let g = g.scaled(Scale::uniform(font_size as _));
            let curr_width = g.h_metrics().advance_width;
            if last_width > 0.0 && last_width != curr_width {
                println!("skip one: {last_width} and {curr_width}");
                skip = true;
                break 'one_font;
            }
            last_width = curr_width;
        }
    }
    if !skip {
        println!("one good");
        if face.glyph_index('我').is_some() {
            let g = make('我', data);
            for line in g {
                for item in line {
                    print!("{item}")
                }
                println!();
            }
        }
    }
}

fn main() {
    fonts().for_each(test);
    test(notosans::REGULAR_TTF)
}

fn ascii_printable() -> impl Iterator<Item = char> {
    // ASCII 可打印字符的编码范围是 32 (空格) 到 126 (波浪号)。
    // 我们可以用一个 u8 类型的范围来表示这个区间。
    // `..=` 表示这是一个包含两端端点的闭区间。
    (32u8..=126u8)
        // 使用 .map() 方法，它会获取范围中的每一个 u8 数字，
        // 并将其转换为一个 char。
        // 对于 0-127 范围内的 u8 值，这种转换是安全且正确的。
        .map(|c| c as char)
}
