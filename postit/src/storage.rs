//! Guardado de las notas en un archivo de texto simple (sin dependencias).

#[derive(Clone, Debug, PartialEq)]
pub struct NoteData {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Color en formato COLORREF (0x00BBGGRR).
    pub color: u32,
    pub font: String,
    /// Tamaño de letra en puntos.
    pub size: i32,
    pub weight: i32,
    pub italic: bool,
    pub pinned: bool,
    pub text: String,
}

impl Default for NoteData {
    fn default() -> Self {
        Self {
            x: 120,
            y: 120,
            w: 280,
            h: 280,
            color: 0x003A_DEF8, // amarillo
            font: "Segoe UI".into(),
            size: 13,
            weight: 400,
            italic: false,
            pinned: true,
            text: String::new(),
        }
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\r', "\\r").replace('\n', "\\n")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

pub fn serialize(notes: &[NoteData]) -> String {
    let mut s = String::new();
    for n in notes {
        s.push_str(&format!(
            "[nota]\nx={}\ny={}\nw={}\nh={}\ncolor={}\nfont={}\nsize={}\nweight={}\nitalic={}\npinned={}\ntext={}\n",
            n.x, n.y, n.w, n.h, n.color, escape(&n.font), n.size, n.weight,
            n.italic as u8, n.pinned as u8, escape(&n.text)
        ));
    }
    s
}

pub fn parse(src: &str) -> Vec<NoteData> {
    let mut notes: Vec<NoteData> = Vec::new();
    for line in src.lines() {
        if line == "[nota]" {
            notes.push(NoteData::default());
            continue;
        }
        let (Some(n), Some((k, v))) = (notes.last_mut(), line.split_once('=')) else {
            continue;
        };
        let num = |old: i32| v.parse().unwrap_or(old);
        match k {
            "x" => n.x = num(n.x),
            "y" => n.y = num(n.y),
            "w" => n.w = num(n.w),
            "h" => n.h = num(n.h),
            "color" => n.color = v.parse().unwrap_or(n.color),
            "font" => n.font = unescape(v),
            "size" => n.size = num(n.size).clamp(6, 200),
            "weight" => n.weight = num(n.weight),
            "italic" => n.italic = v == "1",
            "pinned" => n.pinned = v == "1",
            "text" => n.text = unescape(v),
            _ => {}
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let a = NoteData {
            x: -1500,
            text: "Hola ñandú 📝\r\nruta C:\\n\\ [nota]\r\nx=5".into(),
            italic: true,
            pinned: false,
            ..NoteData::default()
        };
        let b = NoteData::default();
        assert_eq!(parse(&serialize(&[a.clone(), b.clone()])), vec![a, b]);
    }

    #[test]
    fn archivo_danado_no_rompe() {
        assert!(parse("basura\nx=1").is_empty());
        assert_eq!(parse("[nota]\nx=abc\nsize=9999")[0].size, 200);
    }
}
