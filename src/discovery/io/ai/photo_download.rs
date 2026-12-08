use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::http::client;

/// The photo as a base64 data URL, or `None` if the CDN doesn't serve it as an image.
pub async fn download(url: String) -> Option<String> {
    let response = client::get(&url).await.ok()?;

    if !response.successful() {
        return None;
    }

    let mime = response
        .header("content-type")
        .unwrap_or("image/jpeg")
        .split(';')
        .next()
        .unwrap_or("image/jpeg")
        .trim()
        .to_string();

    if !mime.starts_with("image/") || response.bytes().is_empty() {
        return None;
    }

    Some(format!(
        "data:{mime};base64,{}",
        STANDARD.encode(response.bytes())
    ))
}
