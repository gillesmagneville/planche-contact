//! A TrueType font cut down to the glyphs a PDF uses, for embedding.
//!
//! The glyph numbers are kept (the PDF refers to glyphs by number, with an
//! identity CIDToGIDMap): the outlines of the glyphs not used are emptied,
//! and only the tables a PDF reader needs are kept. A DejaVu font of about
//! 700 KB becomes a few kilobytes.

use std::collections::BTreeSet;

/// Tables a PDF reader uses from an embedded TrueType font (ISO 32000-1,
/// 9.9: "cvt ", "fpgm", "glyf", "head", "hhea", "hmtx", "loca", "maxp",
/// "prep").
const KEPT: [&[u8; 4]; 9] = [b"cvt ", b"fpgm", b"glyf", b"head", b"hhea", b"hmtx", b"loca", b"maxp", b"prep"];

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

/// The tables of the font: tag, offset, length.
fn tables(font: &[u8]) -> Option<Vec<([u8; 4], usize, usize)>> {
    let count = u16_at(font, 4)? as usize;
    (0..count)
        .map(|i| {
            let record = 12 + 16 * i;
            let tag: [u8; 4] = font.get(record..record + 4)?.try_into().ok()?;
            let offset = u32_at(font, record + 8)? as usize;
            let length = u32_at(font, record + 12)? as usize;
            font.get(offset..offset + length)?;
            Some((tag, offset, length))
        })
        .collect()
}

/// Glyphs that the composite glyph `data` is made of.
fn components(data: &[u8]) -> Vec<u16> {
    const ARG_1_AND_2_ARE_WORDS: u16 = 0x0001;
    const WE_HAVE_A_SCALE: u16 = 0x0008;
    const MORE_COMPONENTS: u16 = 0x0020;
    const WE_HAVE_AN_X_AND_Y_SCALE: u16 = 0x0040;
    const WE_HAVE_A_TWO_BY_TWO: u16 = 0x0080;
    let mut found = Vec::new();
    let mut at = 10;
    while let (Some(flags), Some(glyph)) = (u16_at(data, at), u16_at(data, at + 2)) {
        found.push(glyph);
        at += 4 + if flags & ARG_1_AND_2_ARE_WORDS != 0 { 4 } else { 2 };
        at += if flags & WE_HAVE_A_SCALE != 0 {
            2
        } else if flags & WE_HAVE_AN_X_AND_Y_SCALE != 0 {
            4
        } else if flags & WE_HAVE_A_TWO_BY_TWO != 0 {
            8
        } else {
            0
        };
        if flags & MORE_COMPONENTS == 0 {
            break;
        }
    }
    found
}

fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// `font` with only the outlines of `used` (and of the glyphs they are made
/// of, and glyph 0); `None` if the font is not a TrueType font it can read.
pub fn subset(font: &[u8], used: impl IntoIterator<Item = u16>) -> Option<Vec<u8>> {
    let tables = tables(font)?;
    let find = |tag: &[u8; 4]| tables.iter().find(|(t, _, _)| t == tag).map(|&(_, o, l)| &font[o..o + l]);
    let head = find(b"head")?;
    let loca = find(b"loca")?;
    let glyf = find(b"glyf")?;
    let glyphs = u16_at(find(b"maxp")?, 4)? as usize;
    let long = u16_at(head, 50)? == 1;
    let offset = |g: usize| -> Option<usize> {
        if long {
            u32_at(loca, 4 * g).map(|o| o as usize)
        } else {
            u16_at(loca, 2 * g).map(|o| 2 * o as usize)
        }
    };
    let outline = |g: usize| -> Option<&[u8]> { glyf.get(offset(g)?..offset(g + 1)?) };

    // The glyphs to keep, with the components of composite glyphs.
    let mut keep: BTreeSet<u16> = used.into_iter().collect();
    keep.insert(0);
    let mut pending: Vec<u16> = keep.iter().copied().collect();
    while let Some(g) = pending.pop() {
        let data = outline(g as usize)?;
        if data.len() >= 10 && (u16_at(data, 0)? as i16) < 0 {
            for component in components(data) {
                if (component as usize) < glyphs && keep.insert(component) {
                    pending.push(component);
                }
            }
        }
    }

    // New glyf and loca (long offsets): the kept outlines, the others empty.
    let mut new_glyf = Vec::new();
    let mut new_loca = Vec::with_capacity(4 * (glyphs + 1));
    for g in 0..glyphs {
        new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
        if keep.contains(&(g as u16)) {
            new_glyf.extend_from_slice(outline(g)?);
            while new_glyf.len() % 4 != 0 {
                new_glyf.push(0);
            }
        }
    }
    new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
    let mut new_head = head.to_vec();
    new_head.get_mut(8..12)?.copy_from_slice(&[0; 4]); // checkSumAdjustment, set below
    new_head.get_mut(50..52)?.copy_from_slice(&1u16.to_be_bytes());

    let mut kept: Vec<([u8; 4], Vec<u8>)> = Vec::new();
    for tag in KEPT {
        let data = match tag {
            b"glyf" => new_glyf.clone(),
            b"loca" => new_loca.clone(),
            b"head" => new_head.clone(),
            _ => match find(tag) {
                Some(data) => data.to_vec(),
                None => continue,
            },
        };
        kept.push((*tag, data));
    }

    // The font file: offset table, table records (sorted by tag), tables.
    let count = kept.len() as u16;
    let mut power = 1u16;
    let mut log2 = 0u16;
    while power * 2 <= count {
        power *= 2;
        log2 += 1;
    }
    let mut out = Vec::new();
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(&(power * 16).to_be_bytes());
    out.extend_from_slice(&log2.to_be_bytes());
    out.extend_from_slice(&(count * 16 - power * 16).to_be_bytes());
    let mut at = 12 + 16 * kept.len();
    let mut head_at = 0;
    for (tag, data) in &kept {
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum(data).to_be_bytes());
        out.extend_from_slice(&(at as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        if tag == b"head" {
            head_at = at;
        }
        at += data.len().div_ceil(4) * 4;
    }
    for (_, data) in &kept {
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
    out.get_mut(head_at + 8..head_at + 12)?.copy_from_slice(&adjustment.to_be_bytes());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ab_glyph::{Font, FontRef};

    #[test]
    fn keeps_the_used_glyphs_and_their_numbers() {
        let full = crate::text::font_bytes(false);
        let face = FontRef::try_from_slice(full).unwrap();
        // "é" may be a composite glyph (e + accent) in DejaVu.
        let used: Vec<u16> = "Aé".chars().map(|c| face.glyph_id(c).0).collect();
        let small = subset(full, used.iter().copied()).expect("subset");
        assert!(small.len() < full.len() / 10, "{} bytes", small.len());

        let cut = FontRef::try_from_slice(&small).expect("a readable font");
        for c in "Aé".chars() {
            let id = face.glyph_id(c);
            let outline = cut.outline(id).expect("the outline of a used glyph");
            assert!(!outline.curves.is_empty());
        }
        let unused = face.glyph_id('Z');
        assert!(cut.outline(unused).is_none(), "an unused glyph keeps its outline");
    }
}
