use crate::error::Result;
use quick_xml::{Reader, Writer, XmlVersion, events::Event};
use std::io::Cursor;

const NCX_MEDIA_TYPE: &str = "application/x-dtbncx+xml";

/// Bind the NCX table of contents to the spine, so readers that rely on
/// `<spine toc="...">` can find it. Returns `None` when the package document
/// has no NCX manifest item and so needs no rewrite.
pub fn bind_spine_toc(content: &[u8]) -> Result<Option<Vec<u8>>> {
    match get_toc(content)? {
        Some(toc) => Ok(Some(with_toc(content, &toc)?)),
        None => Ok(None),
    }
}

/// Find the `id` of the manifest item holding the NCX table of contents, which
/// is what `<spine toc="...">` references.
fn get_toc(content: &[u8]) -> Result<Option<String>> {
    let mut reader = Reader::from_str(str::from_utf8(content)?);

    loop {
        let tag = match reader.read_event()? {
            Event::Empty(tag) | Event::Start(tag) if tag.local_name().as_ref() == "item" => tag,
            Event::Eof => return Ok(None),
            _ => continue,
        };

        let mut id = None;
        let mut is_ncx = false;
        for attribute in tag.attributes().flatten() {
            match attribute.key.local_name().as_ref() {
                "id" => {
                    id = Some(
                        attribute
                            .normalized_value(XmlVersion::Implicit1_0)?
                            .into_owned(),
                    );
                }
                "media-type" => is_ncx = attribute.value.as_ref() == NCX_MEDIA_TYPE,
                _ => (),
            }
        }

        if is_ncx && id.is_some() {
            return Ok(id);
        }
    }
}

fn with_toc(content: &[u8], toc: &str) -> Result<Vec<u8>> {
    let mut reader = Reader::from_str(str::from_utf8(content)?);
    reader.config_mut().trim_text(true);
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);

    loop {
        match reader.read_event()? {
            Event::Start(tag) if tag.name().as_ref() == "spine" => {
                let mut tag = tag.into_owned();
                tag.push_attribute(("toc", toc));
                writer.write_event(Event::Start(tag))?;
            }
            Event::Eof => break,
            event => writer.write_event(event)?,
        }
    }

    Ok(writer.into_inner().into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid">
  <metadata><dc:title xmlns:dc="http://purl.org/dc/elements/1.1/">T</dc:title></metadata>
  <manifest>
    <item id="cover" href="cover.xhtml" media-type="application/xhtml+xml"/>
    <item id="ncx-toc" href="OEBPS/toc.ncx" media-type="application/x-dtbncx+xml"/>
  </manifest>
  <spine>
    <itemref idref="cover"/>
  </spine>
</package>"#;

    #[test]
    fn finds_ncx_id() {
        assert_eq!(get_toc(OPF.as_bytes()).unwrap().as_deref(), Some("ncx-toc"));
    }

    #[test]
    fn none_when_absent() {
        let opf = OPF.replace("application/x-dtbncx+xml", "application/xhtml+xml");
        assert_eq!(get_toc(opf.as_bytes()).unwrap(), None);
    }

    #[test]
    fn handles_start_end_form_and_prefixes() {
        let opf = OPF.replace(
            r#"<item id="ncx-toc" href="OEBPS/toc.ncx" media-type="application/x-dtbncx+xml"/>"#,
            r#"<opf:item id="ncx-toc" media-type="application/x-dtbncx+xml" href="OEBPS/toc.ncx"></opf:item>"#,
        );
        assert_eq!(get_toc(opf.as_bytes()).unwrap().as_deref(), Some("ncx-toc"));
    }

    #[test]
    fn writes_idref_into_spine() {
        let out = with_toc(OPF.as_bytes(), "ncx-toc").unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains(r#"<spine toc="ncx-toc">"#), "{out}");
    }

    #[test]
    fn binds_spine_toc_end_to_end() {
        let out = bind_spine_toc(OPF.as_bytes()).unwrap().unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains(r#"<spine toc="ncx-toc">"#), "{out}");
    }

    #[test]
    fn no_rewrite_without_ncx() {
        let opf = OPF.replace("application/x-dtbncx+xml", "application/xhtml+xml");
        assert_eq!(bind_spine_toc(opf.as_bytes()).unwrap(), None);
    }
}
