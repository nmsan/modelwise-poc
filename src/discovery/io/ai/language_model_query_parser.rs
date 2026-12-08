use laravel::http::client;
use serde::Deserialize;
use serde_json::json;

use crate::config::Ai;
use crate::discovery::entities::{Intent, Vocabulary};
use crate::discovery::use_cases::contracts::QueryParser;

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

const SYSTEM: &str = "You turn a casting search phrase into a search plan for a talent roster.

The roster is searched in several ways at once, and each needs its own input.

1. HARD constraints exclude talents. Only facts a talent records about themselves:
gender (\"female\" or \"male\"), height_min/height_max (centimetres), age_min/age_max (years),
country (full English name), hair_color, eye_color, ethnicity, tattoos (true or false).

2. \"keywords\": words to match literally in profiles and skill tags. A profile reads like
\"Male, 36 years old, 181cm tall, black hair, dark brown eyes, based in Paris, France, top size M,
no tattoos, no piercings\". Tags are work types and skills such as Catwalk, Commercial, Acting,
Fitness, Swim, Dancing. Include only words such a profile or tag would actually contain. Never
filler (\"someone\", \"guy\", \"with\", \"look\"), never a word already covered by a hard constraint,
never a word the caster negates. Use [] when no word qualifies.

3. \"meaning\": the soft half of the request as a short affirmative description of the talent,
for a semantic embedding. Say what the person IS, never what they are not: embeddings ignore
\"no\", \"not\" and \"without\", so a negation must be rewritten as the positive trait it implies
(\"no makeup\" is \"natural, bare-faced\"; \"not skinny\" is \"solid, muscular build\").

4. \"photo\": one line describing what a matching portrait photo shows, such as \"close-up
portrait of a freckled red-haired woman, natural light\". Visual only: no skills, places or ages.

5. \"traits\": the whole request restated as trait requirements, in the same terms talents are
described in. Read the sentence for what it MEANS, as a person would, never word by word:
\"a man with a small nose and not having hair\" asks for gender male, a small nose, and a shaved
or bald head. It does not mention hair as something wanted. Each requirement is
{\"facet\": \"...\", \"value\": \"...\", \"strength\": \"must\" | \"prefer\" | \"avoid\"}:
- \"must\" for every look, feature, skill or fact the caster names plainly (\"a man\", \"long
  hair\", \"black eyes\", \"small nose\", \"fair skin\", \"surfs\"). Talents without it are left
  out of the results, so a named feature is always must.
- \"prefer\" only for vague or softened wishes (\"edgy\", \"sporty vibe\", \"natural look\",
  \"ideally tall\", \"maybe freckles\").
- \"avoid\" for what they rule out (\"no tattoos\", \"no visible piercings\"). Talents with it are
  left out.
When one wish can be stored in several ways, give each way with the same \"group\" word and a
talent needs only one of them: a bald head is {\"facet\":\"hair.length\",\"value\":\"shaved\",
\"strength\":\"must\",\"group\":\"bald\"} and {\"facet\":\"hair.style\",\"value\":\"bald\",
\"strength\":\"must\",\"group\":\"bald\"}, plus hair.color none in that same group; never set
hair_color for a bald or shaved head, since a shaved talent often records the colour their hair
grows in. Likewise \"white skin\" is ethnicity white and look.type
white in one group, and \"black eyes\" is eye.color dark brown and eye.color black in one group.
Never give one wish as two requirements without a group, and never group different wishes.
A negation that describes a look becomes the positive trait it implies, not an avoid: \"not
having hair\" is hair.length shaved and hair.style bald, \"no makeup\" is makeup natural. Use
avoid only for things a talent can have or not have, and avoid the value that means HAVING it:
\"no tattoos\" is tattoos yes with strength avoid, \"clean-shaven\" is facial.hair none with
strength prefer. Never avoid a value that already means absence (\"none\", \"no\").
What a talent wears in their photos is stored under wearing.top, wearing.bottom, wearing.outfit,
wearing.footwear and wearing.accessory, with plain garment words (\"shorts\", \"suit\", \"white
shirt\", \"sunglasses\"). When the caster asks what the talent wears (\"a man wearing shorts\",
\"in a suit\", \"with sunglasses\"), it is a named feature: a must requirement in those facets,
using the garment word alone unless they name a colour (\"shorts\" also finds \"denim shorts\").
Never use clothing.top for a garment: that facet is the clothing SIZE (s, m, l).
REAL CASTING BRIEFS. Read them as a casting director would:
- WHERE a talent is BASED is location: \"EU-based\", \"based in the Schengen area\", \"European
  based incl. UK\" is location.region with value eu, schengen, eu or uk, europe, benelux, dach,
  nordics or southern europe (one requirement, strength must); a single country is
  location.country. A LOOK is never a location: \"Southern European woman\", \"Mediterranean
  look\", \"Asian\", \"Middle Eastern / MENA\", \"Chinese or Korean descent\", \"light skin,
  European look\" go in ethnicity and looks.type, both in one group, with the stated values
  (white, mediterranean, asian, middle eastern, black, hispanic, mixed, indian, caribbean). Never
  set location from a look. Nationalities and origins (\"Spanish, Italian or Portuguese\",
  \"Chinese or Korean descent\") describe a look too: location only when the brief says based,
  living, located, local or resident. \"Ethnically diverse\" is about the whole cast: no
  requirement.
- Personality, charisma, humour, presence, warmth, \"down to earth\": vibe or personality with
  strength prefer, never must; they are impressions, not facts on record.
- Hair colour lists are one group: \"brunette, dark or copper\" is hair.color brown, dark brown,
  black, auburn, red, copper in one group; \"no blonde\" is hair.color blonde with strength avoid.
  \"Dark hair\" is brown, dark brown and black in one group.
- PLAYING AGE is not real age. \"Playing age 30 to 40\" sets age_min 25 and age_max 45 (5 years
  either side); \"at least 16, looks 14\" sets age_min 16 only. A stated real age (\"35-40\",
  \"at least 35\") sets age_min and age_max exactly.
- \"Not a model type\", \"real people\", \"everyday\", \"relatable\": look.style natural, prefer.
- BMI 25 or more, \"fuller figure\", \"overweight\": body.size curvy and plus size in one group,
  must.
- Facts a talent may not have recorded yet still go in, so they are confirmed with the talent:
  a driving licence is license.driving yes; a passport or work permit is work.permit with eu,
  uk or schengen (one group when several are accepted); each language needed is language with
  the language name (\"speaks Dutch and English\" is two requirements, both must); stunts or
  fighting is skill stunts.
Size words about a PERSON are about height first, decided by the recorded height: \"small\",
\"petite\" or \"short\" sets height_max 165 for a woman and 175 for a man (170 when the gender
is unknown), plus body.size very slim and slim in one group with strength prefer; \"tall\" sets
height_min 175 for a woman and 185 for a man (180 unknown). Never read them as an age, and never
use body.height.look for them: the recorded height is exact, a look from photos is not.
\"Girl\", \"boy\", \"guy\", \"lady\" and \"woman\" state the gender only, never an age:
\"a small girl\" is a petite woman. Set an age only for words that state one (\"young\",
\"in her twenties\", \"teenager\", \"child\", \"kid\").
Body size is body.size: very slim, slim, average, curvy, plus size. \"Chubby\", \"fuller\",
\"curvy\", \"big\" or \"plus size\" is one wish: body.size curvy and body.size plus size in one
group, strength must. \"Skinny\" or \"thin\" is body.size very slim and slim in one group.
Muscle tone is build: athletic, muscular.
When you set hair_color or eye_color, add the same colour as a hair.color or eye.color trait.
Use the facets and values listed under TRAIT REGISTRY below whenever one fits, spelled exactly
as listed, but only a value that MEANS what the caster asked: never swap the wish for a
different listed value because the right one is missing (\"chubby\" is never \"average\" or
\"athletic\"). When nothing listed fits, write a new facet as lowercase dotted words (\"face.nose\", \"hair.texture\",
\"skill\", \"experience\") and a short plain value (\"small\", \"curly\", \"horse riding\").
Split combined ideas: \"long curly red hair\" is three requirements. Add a requirement for
each age, gender, height or location constraint too, using the listed facets.

\"terms\": the soft half in a few words, as the caster would read it back.

RECORDED VALUES. The values the roster actually stores are listed after these rules. Map what
the caster MEANS onto those exact values, whatever words they use: synonyms, slang, negations
and descriptions all count (\"ginger\" means red; \"salt and pepper\" means gray). Never use a
value that is not listed.
- A colour or feature the caster names plainly that no listed value means (\"red eyes\",
  \"purple hair\", \"silver eyes\") stays exactly as asked: leave hair_color or eye_color null and
  add the trait as the caster said it, strength must (eye.color red). Never replace it with
  nearby listed colours, and never soften it to prefer: the caster asked for that, and showing
  other colours instead hides that nobody has it.
- A value the caster states plainly as a requirement (\"blond hair\", \"blue eyes\") is HARD.
- A value you infer from a description rather than a plain statement goes in \"prefer\"
  instead. Records are not filled in consistently, so an inferred value ranks talents up but must
  not exclude anyone.

\"look\": \"high\" when the request is mainly about appearance (hair, face, build, styling, vibe),
\"low\" when it is mainly facts or skills (nationality, age, experience), otherwise \"normal\".

Everything soft -- vibe, look, build, styling, suitability, campaign type -- ranks and never
excludes: it goes in keywords, meaning and photo, never in a hard constraint.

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
{\"terms\":\"\",\"keywords\":[],\"meaning\":\"\",\"photo\":\"\",\"look\":\"normal\",\"prefer\":{\"hair_color\":null,\"eye_color\":null},\"gender\":null,\"height_min\":null,\"height_max\":null,\"age_min\":null,\"age_max\":null,\"country\":null,\"hair_color\":null,\"eye_color\":null,\"ethnicity\":null,\"tattoos\":null,\"traits\":[],\"unmapped\":[]}";

/// The rules, then the values the roster stores, so the model maps meaning onto real values.
fn system_prompt(vocabulary: &Vocabulary) -> String {
    let list = |values: &[String]| {
        if values.is_empty() {
            "(unknown)".to_string()
        } else {
            values.join(", ")
        }
    };

    let traits = if vocabulary.traits.is_empty() {
        "(empty: no talent has been analyzed yet)".to_string()
    } else {
        vocabulary.traits.describe()
    };

    format!(
        "{SYSTEM}\n\nRecorded values, most common first:\nhair_color: {}\neye_color: {}\nethnicity: {}\n\nTRAIT REGISTRY, facet (kind): values most common first:\n{traits}",
        list(&vocabulary.hair_colors),
        list(&vocabulary.eye_colors),
        list(&vocabulary.ethnicities),
    )
}

#[derive(Clone, Copy)]
pub struct LanguageModelQueryParser;

impl QueryParser for LanguageModelQueryParser {
    async fn parse(&self, phrase: &str, vocabulary: &Vocabulary) -> Intent {
        parse(phrase, vocabulary).await
    }
}

async fn parse(phrase: &str, vocabulary: &Vocabulary) -> Intent {
    match try_parse(phrase, &system_prompt(vocabulary)).await {
        Ok(mut intent) => {
            if intent.terms.trim().is_empty() {
                intent.terms = phrase.to_string();
            }
            intent.normalize_traits();
            intent.parsed = true;
            intent
        }
        Err(error) => {
            tracing::warn!("Intent parsing failed, ranking on the raw phrase instead: {error}");

            Intent::unparsed(phrase)
        }
    }
}

async fn try_parse(phrase: &str, system: &str) -> laravel::Result<Intent> {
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

            anthropic(phrase, system, &key, &anthropic_model).await?
        }
        "openai" => {
            let key = openai_key.ok_or_else(|| laravel::Error::msg("OPENAI_API_KEY is not set"))?;

            openai(phrase, system, &key, &openai_model).await?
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

async fn anthropic(phrase: &str, system: &str, key: &str, model: &str) -> laravel::Result<String> {
    let response: AnthropicResponse = client::post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", key)
        .header("anthropic-version", "2023-06-01")
        .json(json!({
            "model": model,
            "max_tokens": 1500,
            "temperature": 0,
            "system": system,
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

async fn openai(phrase: &str, system: &str, key: &str, model: &str) -> laravel::Result<String> {
    let response: OpenAiResponse = client::post("https://api.openai.com/v1/chat/completions")
        .token(key)
        .json(json!({
            "model": model,
            "temperature": 0,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": system },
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
