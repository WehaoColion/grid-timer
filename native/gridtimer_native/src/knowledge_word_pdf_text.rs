//! Preserve searchable text in locally drawn Word PDFs. Android's font
//! subsetter can choose a radical for a glyph shared with an ideograph.
//! Only the generated font's one-to-one Unicode mappings may be changed.
use lopdf::{Document, Object};
use std::collections::{BTreeSet, HashMap};

const MAX_PDF: usize = 32 * 1024 * 1024;
const MAX_BITMAP: usize = 65536 / 8;
const RADICALS: &str = include_str!("../assets/unicode/CJKRadicals.txt");

// The same little-endian bitmap is produced by BitSet.toByteArray for
// formatted Word exports. Text and paragraph ordering never cross this API.
#[cfg(any(target_os = "android", test))]
pub(super) fn authored_characters(text: &str) -> [u8; MAX_BITMAP] {
    let mut bits = [0; MAX_BITMAP];
    for c in text
        .chars()
        .map(|c| c as usize)
        .filter(|v| (0x2e80..=0x9fff).contains(v))
    {
        bits[c / 8] |= 1 << (c % 8);
    }
    bits
}

fn replacements(bits: &[u8]) -> HashMap<u16, u16> {
    let contains = |v: u16| {
        bits.get(usize::from(v / 8))
            .is_some_and(|b| b & (1 << (v % 8)) != 0)
    };
    RADICALS
        .lines()
        .filter_map(|line| {
            let mut columns = line.split(';').skip(1);
            let radical = u16::from_str_radix(columns.next()?.trim(), 16).ok()?;
            let han = u16::from_str_radix(columns.next()?.trim(), 16).ok()?;
            // If the author used both, the shared glyph is ambiguous. Preserve
            // the original mapping rather than changing a literal radical.
            (contains(han) && !contains(radical)).then_some((radical, han))
        })
        .collect()
}

fn map_text(bytes: &[u8], pairs: &HashMap<u16, u16>) -> Option<Vec<u8>> {
    let source = std::str::from_utf8(bytes).ok()?;
    let mut in_chars = false;
    let mut changed = false;
    let mut result = String::with_capacity(source.len());
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.ends_with(" beginbfchar") {
            in_chars = true;
        } else if trimmed == "endbfchar" {
            in_chars = false;
        } else if in_chars {
            let mut fields = trimmed.split_ascii_whitespace();
            let from = fields.next()?;
            let to = fields.next()?;
            if fields.next().is_none()
                && from.starts_with('<')
                && from.ends_with('>')
                && to.len() == 6
                && to.starts_with('<')
                && to.ends_with('>')
            {
                let value = u16::from_str_radix(to.get(1..5)?, 16).ok()?;
                if let Some(han) = pairs.get(&value) {
                    let start = line.rfind(to)? + 1;
                    result.push_str(&line[..start]);
                    result.push_str(&format!("{han:04X}"));
                    result.push_str(&line[start + 4..]);
                    changed = true;
                    continue;
                }
            }
        }
        result.push_str(line);
    }
    (changed && !in_chars).then(|| result.into_bytes())
}

// This is never run on arbitrary PDF attachments, only the trusted Android
// PdfDocument output, before preview/share. None keeps the original PDF.
pub(super) fn correct_export(bytes: &[u8], bits: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() > MAX_PDF || !bytes.starts_with(b"%PDF-") || bits.len() > MAX_BITMAP {
        return None;
    }
    let pairs = replacements(bits);
    if pairs.is_empty() {
        return None;
    }
    let mut doc = Document::load_mem(bytes).ok()?;
    let maps: BTreeSet<_> = doc
        .objects
        .values()
        .filter_map(|item| {
            let dict = item.as_dict().ok()?;
            if dict.get(b"Type").ok()?.as_name().ok()? != b"Font" {
                return None;
            }
            dict.get(b"ToUnicode").ok()?.as_reference().ok()
        })
        .collect();
    let mut changed = false;
    for id in maps {
        let Some(Object::Stream(stream)) = doc.objects.get_mut(&id) else {
            continue;
        };
        if stream.content.len() > 2 * 1024 * 1024 {
            continue;
        }
        let data = stream.get_plain_content().ok()?;
        if data.len() > 4 * 1024 * 1024 {
            continue;
        }
        if let Some(fixed) = map_text(&data, &pairs) {
            stream.set_plain_content(fixed);
            stream.compress().ok()?;
            changed = true;
        }
    }
    if !changed {
        return None;
    }
    let mut output = Vec::with_capacity(bytes.len());
    doc.save_to(&mut output).ok()?;
    (output.len() <= MAX_PDF).then_some(output)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_ui_KnowledgeWordPreviewBridge_nativeRestorePdfCharacters(
    env: jni::JNIEnv,
    _class: jni::objects::JClass,
    pdf: jni::objects::JByteArray,
    characters: jni::objects::JByteArray,
) -> jni::sys::jbyteArray {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if env.get_array_length(&pdf).ok()? as usize > MAX_PDF
            || env.get_array_length(&characters).ok()? as usize > MAX_BITMAP
        {
            return None;
        }
        let bits = env.convert_byte_array(&characters).ok()?;
        let input = env.convert_byte_array(&pdf).ok()?;
        let output = correct_export(&input, &bits)?;
        Some(env.byte_array_from_slice(&output).ok()?.into_raw())
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_glyph_must_match_authored_text_without_touching_literal_radicals_or_ids() {
        // Actual API 35 and 36 PDF contained these three substitutions.
        let data = b"3 beginbfchar\n<25E5> <2F06>\n<AC0F> <2EDA>\n<4EE3> <2F47>\nendbfchar\n";
        let fix = |text| map_text(data, &replacements(&authored_characters(text)));
        assert_eq!(
            fix("第二页日本語").unwrap(),
            b"3 beginbfchar\n<25E5> <4E8C>\n<AC0F> <9875>\n<4EE3> <65E5>\nendbfchar\n"
        );
        assert!(fix("第⼆⻚⽇本語").is_none());
        assert!(fix("二⼆ 页⻚ 日⽇").is_none());
        assert!(fix("unrelated").is_none());
        assert!(map_text(
            b"1 beginbfrange\n<0000> <0001> <2F06>\nendbfrange\n",
            &replacements(&authored_characters("二"))
        )
        .is_none());
    }
}
