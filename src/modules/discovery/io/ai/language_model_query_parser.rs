use laravel::http::client;
use serde::Deserialize;
use serde_json::json;

use crate::config::Ai;
use crate::modules::discovery::entities::Intent;
use crate::modules::discovery::use_cases::contracts::QueryParser;

#[derive(Deserialize)]
struct AnthropicResponse {
    content: Vec<AnthropicBlock>,
}

#[derive(Deserialize)]
struct AnthropicBlock {
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct OpenAiResponse {
    choices: Vec<OpenAiChoice>,
}

#[derive(Deserialize)]
struct OpenAiChoice {
    message: OpenAiMessage,
}

#[derive(Deserialize)]
struct OpenAiMessage {
    #[serde(default)]
    content: String,
}

const SYSTEM: &str = "You split a casting search phrase into hard constraints and soft ranking terms.

HARD constraints are facts a talent reports about themselves. Only these fields:
gender (\"female\" or \"male\"), height_min/height_max (centimetres), age_min/age_max (years),
country (full name), hair_color, eye_color, ethnicity, tattoos (true or false).

hair_color, eye_color and ethnicity are recorded fields, so a stated colour such as
\"blond hair\" or \"blue eyes\" is HARD. Use one plain word: blond, brown, black, red,
grey, blue, green, brown, hazel. A figurative or comparative use (\"sun-bleached\",
\"darker than\") stays SOFT.

Everything else -- vibe, look, build, styling, suitability, campaign type -- is SOFT. Put it in \"terms\" as a short phrase. Soft criteria must never become hard
constraints: they rank results, they do not exclude anyone.

Convert units: 5'10\" is 178, 6 foot is 183.
Heights: \"175cm+\" or \"at least 175\" sets only height_min. A stated range like
\"175-180cm\" sets both bounds. A bare height such as \"178cm\" or \"5'10\\\"\" is what the
caster wants to be near, so set height_min to 3cm below it and leave height_max unset --
never make a bare height an exact match, which would exclude almost everyone.
\"young\" is age_max 25. \"in her twenties\" is age_min 20, age_max 29 plus gender female.
\"around 30\", \"about 30\" or \"30-ish\" is a band: age_min 25, age_max 35. A bare age such as
\"a 30 year old\" is age_min 27, age_max 33. Always set an age band when the phrase names an age,
otherwise children rank into adult searches.

List any word you could not place in \"unmapped\".

Reply with only this JSON object, no prose:
{\"terms\":\"\",\"gender\":null,\"height_min\":null,\"height_max\":null,\"age_min\":null,\"age_max\":null,\"country\":null,\"hair_color\":null,\"eye_color\":null,\"ethnicity\":null,\"tattoos\":null,\"unmapped\":[]}";

#[derive(Clone, Copy)]
pub struct LanguageModelQueryParser;

impl QueryParser for LanguageModelQueryParser {
    async fn parse(&self, phrase: &str) -> Intent {
        parse(phrase).await
    }
}

async fn parse(phrase: &str) -> Intent {
    match try_parse(phrase).await {
        Ok(mut intent) => {
            if intent.terms.trim().is_empty() {
                intent.terms = phrase.to_string();
            }
            intent.parsed = true;
            intent
        }
        Err(error) => {
            tracing::warn!("Intent parsing failed, ranking on the raw phrase instead: {error}");

            Intent::unparsed(phrase)
        }
    }
}

async fn try_parse(phrase: &str) -> laravel::Result<Intent> {
    let (provider, anthropic_key, anthropic_model, openai_key, openai_model) = {
        let config = laravel::config();
        let ai = config.section::<Ai>();

        (
            ai.intent_provider.clone(),
            ai.anthropic_key.clone(),
            ai.anthropic_model.clone(),
            ai.openai_key.clone(),
            ai.openai_model.clone(),
        )
    };

    let reply = match provider.as_str() {
        "anthropic" => {
            let key =
                anthropic_key.ok_or_else(|| laravel::Error::msg("ANTHROPIC_API_KEY is not set"))?;

            anthropic(phrase, &key, &anthropic_model).await?
        }
        "openai" => {
            let key = openai_key.ok_or_else(|| laravel::Error::msg("OPENAI_API_KEY is not set"))?;

            openai(phrase, &key, &openai_model).await?
        }
        other => {
            return Err(laravel::Error::msg(format!(
                "unknown INTENT_PROVIDER `{other}`"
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

async fn anthropic(phrase: &str, key: &str, model: &str) -> laravel::Result<String> {
    let response: AnthropicResponse = client::post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", key)
        .header("anthropic-version", "2023-06-01")
        .json(json!({
            "model": model,
            "max_tokens": 400,
            "temperature": 0,
            "system": SYSTEM,
            "messages": [{ "role": "user", "content": phrase }],
        }))
        .ensure_successful()
        .await?
        .json()?;

    Ok(response
        .content
        .first()
        .map(|block| block.text.clone())
        .unwrap_or_default())
}

async fn openai(phrase: &str, key: &str, model: &str) -> laravel::Result<String> {
    let response: OpenAiResponse = client::post("https://api.openai.com/v1/chat/completions")
        .token(key)
        .json(json!({
            "model": model,
            "temperature": 0,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": SYSTEM },
                { "role": "user", "content": phrase },
            ],
        }))
        .ensure_successful()
        .await?
        .json()?;

    Ok(response
        .choices
        .first()
        .map(|choice| choice.message.content.clone())
        .unwrap_or_default())
}
