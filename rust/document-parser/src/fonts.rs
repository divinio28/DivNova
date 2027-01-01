//! Repairs font descriptions before reading, so that signs keep their meaning.
//!
//! A PDF names its signs. Mathematical fonts add a suffix to the usual name
//! (`comma.math`, `zero.s`), which the PDF reader does not know: "0,75" then became
//! "0;75". The Adobe Glyph List says to drop everything from the first point, and to read
//! `f_f` as two signs and `uni2212` or `u1D465` as a number.

use pdf_extract::{Dictionary, Document, Object, Stream};

pub(crate) fn repair(pdf: &mut Document) {
    euro(pdf);
    for object in pdf.objects.values_mut() {
        match object {
            Object::Dictionary(d) => repair_dictionary(d),
            Object::Stream(s) => repair_dictionary(&mut s.dict),
            _ => {}
        }
    }
}

fn repair_dictionary(d: &mut Dictionary) {
    if let Ok(Object::Array(names)) = d.get_mut(b"Differences") {
        for name in names {
            if let Object::Name(n) = name {
                if let Some(better) = usual_name(n) {
                    *n = better;
                }
            }
        }
    }
    if let Ok(Object::Dictionary(encoding)) = d.get_mut(b"Encoding") {
        repair_dictionary(encoding);
    }
}

/// The eurosym package draws € as a C crossed by two bars, which its font calls "A",
/// or as the official sign, which it calls "e".
fn euro(pdf: &mut Document) {
    let fonts: Vec<_> = pdf
        .objects
        .iter()
        .filter(|(_, o)| {
            let name = o.as_dict().and_then(|d| d.get(b"BaseFont")).and_then(Object::as_name);
            name.is_ok_and(|n| n.windows(4).any(|w| w == b"feym"))
        })
        .map(|(id, _)| *id)
        .collect();
    if fonts.is_empty() {
        return;
    }
    let map = b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapType 2 def\n\
        1 begincodespacerange <00> <ff> endcodespacerange\n\
        2 beginbfchar <41> <20ac> <65> <20ac> endbfchar\nendcmap end end\n";
    let map = pdf.add_object(Stream::new(Dictionary::new(), map.to_vec()));
    for id in fonts {
        if let Ok(font) = pdf.get_object_mut(id).and_then(Object::as_dict_mut) {
            font.set("ToUnicode", Object::Reference(map));
        }
    }
}

/// The name without what only concerns its drawing, when it has such a part.
fn usual_name(name: &[u8]) -> Option<Vec<u8>> {
    let end = name.iter().position(|b| *b == b'.')?;
    // ".notdef" has no name before its point.
    (end > 0).then(|| name[..end].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_suffix_only_concerns_the_drawing() {
        assert_eq!(usual_name(b"comma.math").as_deref(), Some(&b"comma"[..]));
        assert_eq!(usual_name(b"zero.s").as_deref(), Some(&b"zero"[..]));
        assert_eq!(usual_name(b".notdef"), None);
        assert_eq!(usual_name(b"comma"), None);
    }
}
