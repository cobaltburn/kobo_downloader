use crate::{
    error::{Error, Result},
    kobo::{parse::bind_spine_toc, request::ContentKey},
};
use aes::{
    Aes128,
    cipher::{
        BlockModeDecrypt as _, KeyInit as _,
        block_padding::{NoPadding, Pkcs7},
    },
};
use base64::{Engine as _, engine::general_purpose};
use std::{
    fs::{self, File},
    io::{Read as _, Write as _},
    path::Path,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

pub fn remove_kobo_drm(
    key: Vec<u8>,
    temp_path: impl AsRef<Path>,
    save_path: impl AsRef<Path>,
    content_keys: Vec<ContentKey>,
) -> Result<()> {
    let mut archive = ZipArchive::new(File::open(&temp_path)?)?;
    let mut new_archive = ZipWriter::new(File::create(save_path)?);
    for i in 0..archive.len() {
        let name = archive
            .name_for_index(i)
            .ok_or_else(|| Error::error(format!("No name for zip entry {i}")))??
            .to_string();

        let content_key = content_keys.iter().find(|e| e.name == name);
        let is_package_document = name.ends_with(".opf");

        // Entries we neither decrypt nor rewrite are copied still compressed.
        if content_key.is_none() && !is_package_document {
            new_archive.raw_copy_file(archive.by_index_raw(i)?)?;
            continue;
        }

        let mut content = Vec::new();
        archive.by_index(i)?.read_to_end(&mut content)?;

        if let Some(c) = content_key {
            content = decrypt_content(&key, content, &c.value)?;
        }
        if is_package_document && let Some(bound) = bind_spine_toc(&content)? {
            content = bound;
        }

        new_archive.start_file(&name, SimpleFileOptions::default())?;
        new_archive.write_all(&content)?;
    }
    new_archive.finish()?.sync_all()?;
    drop(archive);
    fs::remove_file(temp_path)?;
    Ok(())
}

type Aes128EcbDec = ecb::Decryptor<Aes128>;

pub fn decrypt_content(key: &[u8], mut content: Vec<u8>, content_key: &str) -> Result<Vec<u8>> {
    let mut content_key = general_purpose::STANDARD.decode(content_key)?;

    let decrypted_content_key =
        Aes128EcbDec::new_from_slice(key)?.decrypt_padded::<NoPadding>(&mut content_key)?;

    if content.is_empty() || content.len() % 16 != 0 {
        return Err(Error::error(format!(
            "Encrypted content is not AES block aligned ({} bytes)",
            content.len()
        )));
    }

    let decrypted = Aes128EcbDec::new_from_slice(decrypted_content_key)?
        .decrypt_padded::<Pkcs7>(&mut content)?
        .to_vec();

    Ok(decrypted)
}
