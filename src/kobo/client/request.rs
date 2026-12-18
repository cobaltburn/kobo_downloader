use crate::{
    error::{Error, Result},
    kobo::{
        AFFILIATE, APPLICATION_VERSION, Client, DEFAULT_PLATFORM_ID, DEVICE_OS, DEVICE_OS_VERSION,
        DISPLAY_PROFILE, INITIALIZATION, KoboConfigurationResponse, Resources, STORE_API,
        client::{SYNC_HEADER, SYNC_TOKEN_HEADER, TEMP_DIR, TOKEN_TYPE},
        parse::{SignInPage, parse_sign_in_page},
    },
};
use async_compat::Compat;
use bytes::Bytes;
use futures::{Stream, StreamExt as _, future, stream};
use reqwest::Url;
use smol::{fs::File, io::AsyncWriteExt as _};
use std::{collections::BTreeMap, mem, path::PathBuf};

mod auth;
mod book_list;
mod content_info;
mod poll;

pub use auth::*;
pub use book_list::*;
pub use content_info::*;
pub use poll::*;

pub struct SignInSession {
    pub qr_code: Bytes,
    pub code: String,
    pub poll_url: Url,
}

impl Client {
    pub async fn start_sign_in(&self) -> Result<SignInSession> {
        let html = self.activate_on_web().await?;
        let SignInPage { poll, qr, code } = parse_sign_in_page(&html)?;
        let poll_url = Url::parse(&self.resources.sign_in_page)?.join(&poll)?;
        let qr_code = self.get_qr_code(&qr).await?;

        Ok(SignInSession {
            qr_code,
            code,
            poll_url,
        })
    }

    pub async fn authenticate(&self) -> Result<AuthResponse> {
        log::info!("authenticate url: {}", self.resources.device_auth);
        let request = self
            .client
            .post(&self.resources.device_auth)
            .json(&self.user.auth_post())
            .build()?;
        let response = self.client.execute(request).await?.error_for_status()?;
        let content = response.json::<AuthResponse>().await?;

        if content.token_type != TOKEN_TYPE {
            return Err(Error::error("Invalid token type"));
        }

        Ok(content)
    }

    pub async fn initialization(&self) -> Result<Resources> {
        let client = self.client_with_auth()?;
        let url = STORE_API.join(INITIALIZATION).unwrap();
        log::info!("initialization url: {url}");

        let response = client.get(url).send().await?.error_for_status()?;
        let resources = response.json::<KoboConfigurationResponse>().await?;
        Ok(resources.resources)
    }

    pub async fn activate_on_web(&self) -> Result<String> {
        let response = self
            .client
            .get(&self.resources.sign_in_page)
            .query(&[
                ("pwsdid", self.user.device_id.as_str()),
                ("pwspid", DEFAULT_PLATFORM_ID),
                ("wsa", AFFILIATE),
                ("pwsav", APPLICATION_VERSION),
                ("pwsdm", DEFAULT_PLATFORM_ID),
                ("pwspos", DEVICE_OS),
                ("pwspov", DEVICE_OS_VERSION),
            ])
            .send()
            .await?
            .error_for_status()?;
        Ok(response.text().await?)
    }

    pub async fn get_qr_code(&self, qr_path: &str) -> Result<Bytes> {
        let url = Url::parse(&self.resources.sign_in_page)?.join(qr_path)?;
        let client = self.client.clone();
        let response = client.get(url).send().await?.error_for_status()?;
        Ok(response.bytes().await?)
    }

    pub async fn get_book_list(&self) -> Result<BTreeMap<String, Vec<BookMetadata>>> {
        let client = self.client_with_auth()?;
        let url = Url::parse(&self.resources.library_sync)?;
        log::info!("get_book_list url: {url}");
        let mut books: Vec<BookMetadata> = Vec::new();
        let mut pending = Some(client.get(url.clone()).send().await?.error_for_status()?);

        while let Some(mut response) = pending.take() {
            let headers = mem::take(response.headers_mut());

            let next = headers
                .get(SYNC_HEADER)
                .is_some_and(|h| h.as_bytes() == b"continue")
                .then(|| {
                    let mut builder = client.get(url.clone());
                    if let Some(sync_token) = headers.get(SYNC_TOKEN_HEADER) {
                        builder = builder.header(SYNC_TOKEN_HEADER, sync_token.clone());
                    }
                    builder.send()
                });

            let content = match next {
                Some(next) => {
                    let (content, next) =
                        future::join(response.json::<Vec<LibrarySyncEntry>>(), next).await;
                    pending = Some(next?.error_for_status()?);
                    content?
                }
                None => response.json::<Vec<LibrarySyncEntry>>().await?,
            };

            books.extend(
                content
                    .into_iter()
                    .filter_map(|e| e.new_entitlement)
                    .filter(|e| e.book_entitlement.accessibility != "Preview")
                    .map(|e| e.book_metadata),
            );
        }

        let mut series: BTreeMap<String, Vec<BookMetadata>> = BTreeMap::new();
        for book in books {
            match series.get_mut(&book.series.name) {
                Some(entry) => entry.push(book),
                None => {
                    series.insert(book.series.name.clone(), vec![book]);
                }
            }
        }
        series
            .values_mut()
            .for_each(|e| e.sort_unstable_by_key(|e| e.series.number_float));

        Ok(series)
    }

    pub fn book_cover_stream<'a>(
        &'a self,
        cover_ids: &'a [impl AsRef<str>],
    ) -> impl Stream<Item = Result<(Bytes, String)>> + 'a {
        stream::iter(cover_ids)
            .map(move |id| async move {
                let url = self.resources.image_url(id);
                let request = self.client.get(url).send().await?.error_for_status()?;
                let bytes = request.bytes().await?;
                Ok::<_, Error>((bytes, id.as_ref().to_string()))
            })
            .buffer_unordered(5)
    }

    pub async fn download_raw_epub(&self, product_id: &str) -> Result<(PathBuf, Vec<ContentKey>)> {
        let client = self.client_with_auth()?;
        let url = self.resources.content_access_book(&product_id);
        let request = client
            .get(url)
            .query(&[("DisplayProfile", DISPLAY_PROFILE)]);
        let response = Compat::new(request.send()).await?.error_for_status()?;
        let content_info = Compat::new(response.json::<ContentInfo>()).await?;

        let (drm_type, download_url) = content_info
            .content_url()
            .map(|c| (c.drm_type.clone(), c.download_url.clone()))
            .ok_or_else(|| Error::error("No valid download urls found"))?;
        log::debug!("drm type: {drm_type}");

        let response = Compat::new(client.get(download_url).send())
            .await?
            .error_for_status()?;
        let mut stream = response.bytes_stream();

        let temp_path = TEMP_DIR.join(product_id);

        let mut file = File::create(&temp_path).await?;
        while let Some(bytes) = Compat::new(stream.next()).await {
            file.write_all(&bytes?).await?;
        }
        file.flush().await?;
        Ok((temp_path, content_info.content_keys))
    }
}
