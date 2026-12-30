use super::*;
use axum::{body::Bytes, extract::OriginalUri};
use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    path::PathBuf,
    time::Instant,
};
use tokio::sync::{Mutex, Semaphore};

include!(concat!(env!("OUT_DIR"), "/bundle.rs"));

const CATALOGS: [(&str, &str); 6] = [
    ("get-skins", "skins"),
    ("get-agents", "agents"),
    ("get-pins", "collectibles"),
    ("get-stickers", "stickers"),
    ("get-keychains", "keychains"),
    ("get-musics", "music_kits"),
];
const LIMIT: usize = 2 * 1024 * 1024;
const IMAGE_PREFIX: &str = "./image.php?k=";

struct Catalog {
    compressed: Bytes,
    plain: Bytes,
    etag: String,
}
pub struct Media {
    dir: PathBuf,
    catalogs: HashMap<&'static str, Catalog>,
    sources: Params,
    locks: Vec<Mutex<()>>,
    retry: Mutex<HashMap<String, Instant>>,
    downloads: Semaphore,
}
fn compressed_file(name: &str) -> Startup<Bytes> {
    let file = format!("data/zh-CN/{name}.json.gz");
    if let Some(dir) = env::var_os("WP_CATALOG_DIR") {
        return Ok(std::fs::read(PathBuf::from(dir).join(format!("{name}.json.gz")))?.into());
    }
    Ok(Bytes::from_static(
        bundled(&file).ok_or("Missing embedded catalog")?,
    ))
}
fn decode(bytes: &[u8]) -> Startup<Bytes> {
    let mut buf = Vec::new();
    GzDecoder::new(bytes).read_to_end(&mut buf)?;
    Ok(buf.into())
}
fn permitted(key: &str, url: &str) -> bool {
    let valid = if let Some(rest) =
        url.strip_prefix("https://community.akamai.steamstatic.com/economy/image/")
    {
        rest.strip_suffix("/256x198").is_some_and(|s| {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        })
    } else if let Some(rest) = url.strip_prefix("https://cdn.steamstatic.com/apps/730/icons/econ/")
    {
        rest.ends_with(".png")
            && !rest.contains("..")
            && rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/_-.".contains(&b))
    } else {
        false
    };
    valid && format!("{:x}", Sha256::digest(url.as_bytes())) == key
}
impl Media {
    pub fn load() -> Startup<Self> {
        let mut sources = Params::new();
        for prefix in "0123456789abcdef".chars() {
            let data = decode(&compressed_file(&format!("sources-{prefix}"))?)?;
            for (key, url) in serde_json::from_slice::<Params>(&data)? {
                if !permitted(&key, &url) {
                    return Err("Invalid image source".into());
                }
                sources.insert(key, url);
            }
        }
        let mut catalogs = HashMap::new();
        for (_, name) in CATALOGS {
            let compressed = compressed_file(name)?;
            let plain = decode(&compressed)?;
            let items: Vec<Value> = serde_json::from_slice(&plain)?;
            if items.is_empty() {
                return Err("Empty catalog".into());
            }
            for item in items {
                let url = item["image"].as_str().ok_or("Missing image")?;
                if !url
                    .strip_prefix(IMAGE_PREFIX)
                    .is_some_and(|key| sources.contains_key(key))
                    && !url
                        .strip_prefix("./data/zh-CN/images/")
                        .is_some_and(valid_png_name)
                {
                    return Err("Unrecognized catalog image".into());
                }
            }
            let etag = format!("W/\"{:x}\"", Sha256::digest(&compressed));
            catalogs.insert(
                name,
                Catalog {
                    compressed,
                    plain,
                    etag,
                },
            );
        }
        Ok(Self {
            dir: config("WP_THUMB_DIR", "data/thumb-cache").into(),
            catalogs,
            sources,
            locks: (0..256).map(|_| Mutex::new(())).collect(),
            retry: Mutex::new(HashMap::new()),
            downloads: Semaphore::new(8),
        })
    }

    // Keys come from the validated catalog, never from an arbitrary URL.
    fn path(&self, key: &str) -> PathBuf {
        self.dir.join(&key[..2]).join(format!("{key}.png"))
    }

    async fn resolve(&self, client: &reqwest::Client, key: &str) -> Result<Bytes> {
        let url = self.sources.get(key).ok_or(MISSING)?;
        let file = self.path(key);
        let slot = usize::from_str_radix(&key[..2], 16).map_err(|_| BAD)?;
        let _lock = self.locks[slot].lock().await;
        if let Ok(bytes) = tokio::fs::read(&file).await
            && png(&bytes)
        {
            return Ok(bytes.into());
        }
        if self
            .retry
            .lock()
            .await
            .get(key)
            .is_some_and(|t| t.elapsed() < Duration::from_secs(120))
        {
            return Err(UPSTREAM);
        }
        let _permit = self.downloads.acquire().await.map_err(|_| UPSTREAM)?;
        let result = self.download(client, url, &file).await;
        if result.is_err() {
            self.retry
                .lock()
                .await
                .insert(key.to_owned(), Instant::now());
        }
        result
    }
    async fn download(
        &self,
        client: &reqwest::Client,
        url: &str,
        path: &std::path::Path,
    ) -> Result<Bytes> {
        let dir = path.parent().ok_or(BAD)?;
        tokio::fs::create_dir_all(dir).await.map_err(|_| UPSTREAM)?;
        let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|_| UPSTREAM)?;
        let mut reply = client
            .get(url)
            .timeout(Duration::from_secs(8))
            .send()
            .await
            .map_err(|_| UPSTREAM)?;
        if reply.status() != StatusCode::OK {
            return Err(UPSTREAM);
        }
        let mut data = Vec::new();
        while let Some(bytes) = reply.chunk().await.map_err(|_| UPSTREAM)? {
            if data.len() + bytes.len() > LIMIT {
                return Err(UPSTREAM);
            }
            data.extend_from_slice(&bytes);
        }
        if !png(&data) {
            return Err(UPSTREAM);
        }
        let path = path.to_owned();
        tokio::task::spawn_blocking(move || {
            file.write_all(&data).map_err(|_| UPSTREAM)?;
            file.persist(path).map_err(|_| UPSTREAM)?;
            Ok(Bytes::from(data))
        })
        .await
        .map_err(|_| UPSTREAM)?
    }

    pub async fn cli(&self, client: &reqwest::Client, args: &[String]) -> Startup<()> {
        let status = args[0] == "cache-status";
        let name = args.get(1).map(String::as_str).unwrap_or("all");
        if (!status && args[0] != "cache-images")
            || (name != "all" && !self.catalogs.contains_key(name))
            || args.len() > 4
        {
            return Err("Usage: weaponpaints cache-status | cache-images [all|skins|agents|music_kits|keychains|collectibles|stickers] [limit] [weapon_ak47]".into());
        }
        let limit = match args.get(2) {
            Some(n) => n.parse::<usize>()?,
            None => usize::MAX,
        };
        let mut keys = std::collections::BTreeSet::new();
        for (&group, c) in &self.catalogs {
            if name != "all" && name != group {
                continue;
            }
            for item in serde_json::from_slice::<Vec<Value>>(&c.plain)? {
                if args
                    .get(3)
                    .is_some_and(|w| item["weapon"]["id"] != w.as_str())
                {
                    continue;
                }
                if let Some(key) = item["image"]
                    .as_str()
                    .and_then(|s| s.strip_prefix(IMAGE_PREFIX))
                {
                    keys.insert(key.to_owned());
                }
            }
        }
        if keys.is_empty() {
            return Err("No matching thumbnails".into());
        }
        let (mut existing, mut added, mut failed) = (0, 0, 0);
        for key in &keys {
            if self.path(key).is_file() {
                existing += 1;
                continue;
            }
            if status || added + failed >= limit {
                continue;
            }
            match self.resolve(client, key).await {
                Ok(_) => added += 1,
                Err(_) => failed += 1,
            }
            if failed >= 10 && added == 0 {
                return Err("Repeated download failures".into());
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        println!(
            "total={} existing={existing} added={added} failed={failed} remaining={}",
            keys.len(),
            keys.len() - existing - added
        );
        if failed > 0 {
            return Err("Some thumbnails could not be cached".into());
        }
        Ok(())
    }
}
fn png(data: &[u8]) -> bool {
    data.len() >= 45
        && data.len() <= LIMIT
        && data.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")
        && data.ends_with(b"IEND\xae\x42\x60\x82")
        && [16, 20]
            .iter()
            .all(|&i| (1..=4096).contains(&u32::from_be_bytes(data[i..i + 4].try_into().unwrap())))
}
fn valid_png_name(file: &str) -> bool {
    file.strip_suffix(".png")
        .is_some_and(|id| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))
}
pub async fn image(
    State(app): State<Shared>,
    Query(q): Query<Params>,
    h: HeaderMap,
) -> Result<Response> {
    let key = q.get("k").ok_or(MISSING)?;
    let origin = app.media.sources.get(key).ok_or(MISSING)?;
    let etag = format!("\"{key}\"");
    let mut response = if h
        .get(header::IF_NONE_MATCH)
        .is_some_and(|x| x == etag.as_str())
    {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        match app.media.resolve(&app.http, key).await {
            Ok(bytes) => ([(header::CONTENT_TYPE, "image/png")], bytes).into_response(),
            Err(_) => return Ok(Redirect::temporary(origin).into_response()),
        }
    };
    response
        .headers_mut()
        .insert(header::ETAG, etag.parse().unwrap());
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        "public, max-age=2592000, immutable".parse().unwrap(),
    );
    Ok(response)
}

fn gzip_ok(h: &HeaderMap) -> bool {
    h.get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.split(',')
                .any(|encoding| encoding.trim().eq_ignore_ascii_case("gzip"))
        })
}
pub async fn catalog(app: &App, action: &str, q: &Params, h: &HeaderMap) -> Result<Response> {
    let name = CATALOGS
        .iter()
        .find(|(a, _)| *a == action)
        .map(|(_, n)| *n)
        .ok_or(MISSING)?;
    let lang = q.get("lang").map(String::as_str).unwrap_or("en");
    let mut response = if lang == "zh-CN" {
        let c = &app.media.catalogs[name];
        let mut r = if h
            .get(header::IF_NONE_MATCH)
            .is_some_and(|v| v == c.etag.as_str())
        {
            StatusCode::NOT_MODIFIED.into_response()
        } else if gzip_ok(h) {
            ([(header::CONTENT_ENCODING, "gzip")], c.compressed.clone()).into_response()
        } else {
            c.plain.clone().into_response()
        };
        r.headers_mut()
            .insert(header::ETAG, c.etag.parse().unwrap());
        r.headers_mut()
            .insert(header::VARY, "Accept-Encoding".parse().unwrap());
        r
    } else {
        let (locale, region) = lang
            .split_once('-')
            .map_or((lang, None), |(l, r)| (l, Some(r)));
        if locale.len() != 2
            || !locale.bytes().all(|v| v.is_ascii_lowercase())
            || region.is_some_and(|r| {
                !(2..=4).contains(&r.len()) || !r.bytes().all(|v| v.is_ascii_alphabetic())
            })
        {
            return Err(BAD);
        }
        let url = format!(
            "https://raw.githubusercontent.com/ByMykel/CSGO-API/main/public/api/{lang}/{name}.json"
        );
        let reply = app
            .http
            .get(url)
            .timeout(Duration::from_secs(30))
            .send()
            .await
            .map_err(|_| UPSTREAM)?;
        if reply.status() != StatusCode::OK {
            return Err(UPSTREAM);
        }
        let bytes = reply.bytes().await.map_err(|_| UPSTREAM)?;
        if !bytes.starts_with(b"[") {
            return Err(UPSTREAM);
        }
        bytes.into_response()
    };
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        "application/json; charset=utf-8".parse().unwrap(),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        "public, max-age=3600, stale-if-error=86400"
            .parse()
            .unwrap(),
    );
    Ok(response)
}
pub async fn asset(State(app): State<Shared>, OriginalUri(uri): OriginalUri) -> Result<Response> {
    let path = uri.path().strip_prefix(app.site.path()).ok_or(MISSING)?;
    let local = path
        .strip_prefix("data/zh-CN/images/")
        .filter(|f| valid_png_name(f));
    if local.is_none() && !path.starts_with("assets/") && !path.starts_with("js/") {
        return Err(MISSING);
    }
    let mime = match path.rsplit('.').next() {
        Some("png") => "image/png",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("woff2") => "font/woff2",
        Some("svg") => "image/svg+xml",
        Some("txt") => "text/plain",
        _ => return Err(MISSING),
    };
    let bytes = if let Some(data) = bundled(path) {
        Bytes::from_static(data)
    } else if let (Some(file), Some(root)) = (local, env::var_os("WP_CATALOG_DIR")) {
        Bytes::from(
            tokio::fs::read(PathBuf::from(root).join("images").join(file))
                .await
                .map_err(|_| MISSING)?,
        )
    } else {
        return Err(MISSING);
    };
    Ok((
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        bytes,
    )
        .into_response())
}
