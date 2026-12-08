//! One JSON-returning call to a language model, with images, for the trait analyzers.
//!
//! The provider follows `TRAIT_PROVIDER`, or `INTENT_PROVIDER` when that is unset, so the analyzers
//! and the query parser can share a key. Both providers are asked for a JSON object and the reply
//! is parsed here; a malformed reply is an error for the caller's section, not a crash.

use laravel::http::client;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::config::Ai;

/// Vision calls with several photos take a while; the client's 30s default is too short.
const TIMEOUT_SECONDS: i64 = 180;

/// An image as a `data:image/...;base64,...` URL, with a caption the model sees before it.
pub struct Image {
    pub caption: String,
    pub data_url: String,
}

/// Ask for a JSON object. `user` is the text after the images.
pub async fn complete_json(system: &str, user: &str, images: &[Image]) -> laravel::Result<Value> {
    // One retry: a slow or rate-limited call is the usual failure, and a second try usually
    // lands. A section that fails twice is reported and analyzed again on the next run.
    match complete_json_once(system, user, images).await {
        Ok(value) => Ok(value),
        Err(error) => {
            tracing::warn!(%error, "language model call failed; retrying once");
            laravel::task::sleep(3.seconds()).await;
            complete_json_once(system, user, images).await
        }
    }
}

async fn complete_json_once(
    system: &str,
    user: &str,
    images: &[Image],
) -> laravel::Result<Value> {
    let settings = {
        let config = laravel::config();
        let ai = config.section::<Ai>();

        Settings {
            provider: ai
                .trait_provider
                .clone()
                .unwrap_or_else(|| ai.intent_provider.clone()),
            anthropic_key: ai.anthropic_key.clone(),
            anthropic_model: ai.trait_anthropic_model.clone(),
            openai_key: ai.openai_key.clone(),
            openai_model: ai.trait_openai_model.clone(),
        }
    };

    let reply = match settings.provider.as_str() {
        "anthropic" => {
            let key = settings
                .anthropic_key
                .filter(|k| !k.trim().is_empty())
                .ok_or_else(|| laravel::Error::msg("ANTHROPIC_API_KEY is not set"))?;

            anthropic(system, user, images, &key, &settings.anthropic_model).await?
        }
        "openai" => {
            let key = settings
                .openai_key
                .filter(|k| !k.trim().is_empty())
                .ok_or_else(|| laravel::Error::msg("OPENAI_API_KEY is not set"))?;

            openai(system, user, images, &key, &settings.openai_model).await?
        }
        other => {
            return Err(laravel::Error::msg(format!(
                "unknown TRAIT_PROVIDER `{other}`"
            )));
        }
    };

    let json = reply
        .find('{')
        .zip(reply.rfind('}'))
        .map(|(start, end)| &reply[start..=end])
        .ok_or_else(|| laravel::Error::msg("no JSON object in the model's reply"))?;

    Ok(serde_json::from_str(json)?)
}

struct Settings {
    provider: String,
    anthropic_key: Option<String>,
    anthropic_model: String,
    openai_key: Option<String>,
    openai_model: String,
}

async fn openai(
    system: &str,
    user: &str,
    images: &[Image],
    key: &str,
    model: &str,
) -> laravel::Result<String> {
    let mut content: Vec<Value> = Vec::new();

    for image in images {
        content.push(json!({ "type": "text", "text": image.caption }));
        content.push(json!({
            "type": "image_url",
            "image_url": { "url": image.data_url, "detail": "high" },
        }));
    }
    content.push(json!({ "type": "text", "text": user }));

    let response = client::post("https://api.openai.com/v1/chat/completions")
        .token(key)
        .timeout(TIMEOUT_SECONDS.seconds())
        .json(json!({
            "model": model,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": content },
            ],
        }))
        .await?;

    if !response.successful() {
        return Err(laravel::Error::msg(format!(
            "OpenAI returned {}: {}",
            response.status(),
            truncate(&response.text(), 400)
        )));
    }

    let body: Value = response.json()?;

    Ok(body["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default()
        .to_string())
}

async fn anthropic(
    system: &str,
    user: &str,
    images: &[Image],
    key: &str,
    model: &str,
) -> laravel::Result<String> {
    let mut content: Vec<Value> = Vec::new();

    for image in images {
        let (media_type, data) = split_data_url(&image.data_url)?;

        content.push(json!({ "type": "text", "text": image.caption }));
        content.push(json!({
            "type": "image",
            "source": { "type": "base64", "media_type": media_type, "data": data },
        }));
    }
    content.push(json!({ "type": "text", "text": user }));

    // Server-side fallback: if the model declines (a safety classifier refusal), the API retries
    // on a fallback model it picks, instead of returning nothing.
    let response = client::post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", key)
        .header("anthropic-version", "2023-06-01")
        .header("anthropic-beta", "server-side-fallback-2026-07-01")
        .timeout(TIMEOUT_SECONDS.seconds())
        .json(json!({
            "model": model,
            "max_tokens": 16000,
            "output_config": { "effort": "low" },
            "fallbacks": "default",
            "system": system,
            "messages": [{ "role": "user", "content": content }],
        }))
        .await?;

    if !response.successful() {
        return Err(laravel::Error::msg(format!(
            "Anthropic returned {}: {}",
            response.status(),
            truncate(&response.text(), 400)
        )));
    }

    let body: Value = response.json()?;

    if body["stop_reason"] == "refusal" {
        return Err(laravel::Error::msg(format!(
            "the model declined: {}",
            body["stop_details"]["category"]
        )));
    }

    // Thinking blocks come first and carry no answer; the reply is the text blocks.
    Ok(body["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join(""))
}

fn split_data_url(url: &str) -> laravel::Result<(&str, &str)> {
    let rest = url
        .strip_prefix("data:")
        .ok_or_else(|| laravel::Error::msg("an image must be a data URL"))?;
    let (meta, data) = rest
        .split_once(',')
        .ok_or_else(|| laravel::Error::msg("malformed data URL"))?;

    Ok((meta.trim_end_matches(";base64"), data))
}

fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}
