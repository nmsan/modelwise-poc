//! Splits a pasted casting brief into roles with one language-model call.

use serde::Deserialize;

use crate::discovery::entities::BriefRole;
use crate::discovery::use_cases::contracts::BriefReader;

use super::language_model::complete_json;

const SYSTEM: &str = "You read casting briefs for a talent agency and list the roles to cast.

A brief is usually an email from a casting director or client. It may hold one role or many,
in any language, mixed with greetings, signatures, forwarded headers, shoot dates, fees,
buyout and usage terms, deadlines and self-tape instructions.

Return {\"roles\": [...]}, one entry per distinct role to cast, in the brief's order. Each role:
- \"title\": a short English name for it, such as \"Mother, 35-40\" or \"Male runner\".
- \"people\": how many people the brief wants for this role, as a number, or null if unsaid.
- \"search\": the role as ONE search request in plain English, written as a casting director
  would type it into a talent search: who the person is (gender, age or playing age, height,
  build, body size, hair, eyes, skin and look, ethnicity or origins as the brief words them),
  where they must live or be able to work (country, region, EU or Schengen work permit),
  languages, driving licence, skills, sports, tattoos or piercings, and the personality or vibe.
  Use only what the brief says: never add a wish, a vibe or a note of your own, and never
  say what is open or not required. Keep the brief's own strength words: \"must\", \"ideally\", \"no\", \"not\". Repeat in EVERY role
  the wishes the brief states for all roles (\"all talents must be based in the Benelux\",
  \"everyone needs a driving licence\"). Translate other languages into English. Never name the
  client, brand, product, campaign type or story (\"for a supermarket commercial\", \"the
  son's friend\"), nor dates, fees, buyout, usage, deadlines or how to apply: the search cannot
  check them and they pull in the wrong talents. Leave out what the person wears on set.
- \"not_searched\": short English notes of what the brief asks of this role that the search
  cannot check: shoot or fitting dates, availability, fee, buyout, exclusivity or competing
  brands, \"must not have worked for X\". [] when none.

A role with alternatives (\"a woman or a man\") is one role; say both in its search. Several
people with the same description (\"3 women aged 30-40\") are one role with people 3. Different
descriptions are different roles, even for the same scene. Mood images, links and attachments
are not roles. If the text holds no role to cast, return {\"roles\": []}.";

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    roles: Vec<BriefRole>,
}

/// Reads briefs with the trait analyzers' model, which follows `TRAIT_PROVIDER`.
pub struct LanguageModelBriefReader;

impl BriefReader for LanguageModelBriefReader {
    async fn read(&self, brief: &str) -> laravel::Result<Vec<BriefRole>> {
        let input = format!("The brief:\n\n{brief}\n\nList the roles. JSON only.");
        let reply: Reply = serde_json::from_value(complete_json(SYSTEM, &input, &[]).await?)?;

        Ok(reply.roles)
    }
}
