use crate::error::{Error, Result};
use tl::ParserOptions;

const POLL_ENDPOINT: &str = "data-poll-endpoint";
const SECTION_ID: &str = "activateOnWeb";
const QR_CLASS: &str = "sign-in-qr";
const CODE: &str = "code";
const SRC: &str = "src";

#[derive(Debug, Clone)]
pub struct SignInPage {
    pub poll: String,
    pub qr: String,
    pub code: String,
}

pub fn parse_sign_in_page(html: &str) -> Result<SignInPage> {
    let dom = tl::parse(html, ParserOptions::default())?;
    let parser = dom.parser();

    let poll = dom
        .get_element_by_id(SECTION_ID)
        .and_then(|n| n.get(parser)?.as_tag())
        .and_then(|t| t.attributes().get(POLL_ENDPOINT).flatten())
        .ok_or(Error::error("data-poll-endpoint not found"))?
        .as_utf8_str()
        .to_string();

    let qr = dom
        .get_elements_by_class_name(QR_CLASS)
        .last()
        .and_then(|n| n.get(parser)?.as_tag())
        .and_then(|t| t.attributes().get(SRC).flatten())
        .ok_or(Error::error("qrcode not found"))?
        .as_utf8_str()
        .to_string();

    let code = dom
        .get_elements_by_class_name(CODE)
        .last()
        .and_then(|n| n.get(parser)?.as_tag())
        .ok_or(Error::error("code not found"))?
        .inner_text(parser)
        .to_string();

    Ok(SignInPage { poll, qr, code })
}
