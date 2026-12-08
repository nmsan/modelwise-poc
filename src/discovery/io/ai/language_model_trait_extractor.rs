use futures_util::future::join_all;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::config::Ai;
use crate::discovery::entities::{
    BodyReading, LabelledPhoto, NoseReading, OnboardingSections, Trait, TraitVocabulary,
};
use crate::discovery::use_cases::contracts::{PhotoReader, TraitExtractor};

use super::language_model::{Image, complete_json};
use super::photo_download::download;

/// Portrait crop, JPEG. Large enough to read a face, small enough to keep eight photos cheap.
const TRANSFORM: &str = "?twic=v1/cover=640x800/output=jpeg";

/// The rules every analyzer shares: the shape of a trait, and reusing the registry.
const SHARED: &str = "You describe one talent (a model or actor) for a casting search, as
trait statements. A trait is
{\"facet\": \"...\", \"value\": \"...\", \"kind\": \"...\", \"confidence\": 0.0, \"evidence\": \"...\"}
- facet: lowercase words joined by dots, from general to specific: \"hair.color\",
  \"hair.length\", \"face.nose\", \"build\", \"skill\", \"experience\".
- value: a short plain English value in lowercase: \"strawberry blonde\", \"long\", \"small\",
  \"horse riding\". Translate other languages into English.
- kind: \"fact\" (a recorded fact), \"appearance\" (how they look), \"skill\" (what they can
  do), \"experience\" (work they have done), or \"availability\".
- confidence: 0 to 1, how sure the input makes you.
- evidence: the words, or the photo and what in it, that justify the trait.

One idea per trait: \"long curly red hair\" is hair.length long, hair.texture curly and
hair.color red. Never put two values in one trait.

REUSE THE REGISTRY FOR SPELLING ONLY. The facets and values already in use are listed below.
When a listed value means EXACTLY what you see or read, write it as spelled there (you would
write \"blond\", \"blonde\" is listed: write \"blonde\"). Never pick a listed value that differs
in any way, such as another colour, garment, number, size or a broader or narrower word: a purple
t-shirt is \"purple t-shirt\" even when only \"blue t-shirt\" is listed, shoe size 31 is \"31\",
\"light blue\" eyes are \"light blue\". Being exact matters more than reusing: a wrong value
sends the talent to the wrong searches. Write a new value whenever nothing listed is exactly
right, and a new facet only when no listed facet fits.

Reply with only a JSON object: {\"traits\": [...]}.";

const CHARACTERISTICS: &str = "INPUT: the talent's answers on the Characteristics step of
onboarding, as JSON. They chose most fields from a list; *_other fields are free text they typed
when the list had nothing that fit, possibly in Dutch or French. All of it is self-reported.

Read EACH field on its own and write the traits it supports:
- hair_color and hair_color_other: hair.color. When the chosen value is \"other\" or missing,
  read the other box. Keep a precise shade as the value (\"strawberry blonde\", \"dark blonde\")
  and add the broad colour as a second hair.color trait (\"blonde\") with confidence 0.8. Read
  extra detail in the box into its own facet (\"highlighted dark blonde\" adds hair.highlights
  yes). \"none\" or bald means hair.color none and hair.length shaved.
- eye_color: eye.color.
- ethnicity and ethnicity_other: ethnicity, as the talent stated it. Never infer one.
- looks: each tag is a look.type the talent identifies with, kind fact.
- height (cm): height.band, one of \"under 150\", \"150-159\", \"160-169\", \"170-179\",
  \"180-189\", \"190+\". Ignore a height under 120 or over 230: it is a typing error.
- clothing_size_top: clothing.top (\"xs\", \"s\", \"m\", \"l\", \"xl\", or as recorded).
  cup_size: cup.size as recorded. shoe_size (EU): shoe.size as a whole number (\"40\").
  Never write chest, waist, hips or inside_leg as traits: they are numbers searched directly.
  When chest, waist and hips are all present and plausible, add body.proportions
  (\"hourglass\", \"straight\", \"pear\", \"inverted triangle\") with confidence 0.6.
  Skip any value that is clearly not real (a waist of 1, a shoe size of 400).
- tattoos, piercings (1 or 0): tattoos yes/no, piercings yes/no.
Stated values have confidence 1. Lower it only when the other box is ambiguous.
Every trait here has kind fact, except hair and eye traits, which are appearance.";

const PROFESSIONAL: &str = "INPUT: the talent's Professional background from onboarding:
modelling experience tags and profession tags they picked from a list, and \"other_categories\",
free text they typed, possibly in Dutch or French, often a list separated by slashes or commas.
Their skill tags are included for context only: do not repeat them as traits.

Read the free text for what it MEANS and split it into one trait per idea:
\"Lingerie/ Swimwear\" is experience lingerie and experience swimwear;
\"Video presentatie voor bedrijven\" is experience presenting and experience corporate video;
\"Horse riding / DJ\" is skill horse riding and profession dj; \"family jobs\" is experience
family shoots. Each picked tag becomes an experience or profession trait too (\"Catwalk\" is
experience runway; \"Acting\" is profession actor).
Facets: experience (kind experience) for kinds of work done, profession (kind experience) for
roles they work in, skill (kind skill) for abilities, language (kind skill) for languages.
Picked tags and plainly written text have confidence 1. A broader category you infer from them
(presenting implies profession presenter) has confidence 0.6.";

const PHOTOS: &str = "INPUT: photos of ONE talent, each labelled: their profile picture,
portfolio shots, activity photos (doing a sport or hobby), and close-ups of tattoos or piercings.
Hair, makeup and styling can change between shoots; describe the person, and say how sure the
photos make you.

Describe what is VISIBLE, as appearance traits for casting:
- hair.color, hair.length (shaved, very short, short, medium, long, very long), hair.texture
  (straight, wavy, curly, coily), hair.style (bald, buzz cut, braids, locs, bun, fringe, ...)
- facial.hair (none, stubble, short beard, full beard, moustache, goatee)
- face.shape, face.nose.shape (straight, button, aquiline, hooked, upturned), face.lips (thin, medium, full), face.eyebrows (thin, medium, thick, bushy),
  face.jawline (soft, defined, square), face.cheekbones (high, soft), face.smile (gap teeth,
  dimples, wide), face.features (freckles, beauty mark, strong features, delicate features)
- skin.features: freckles, vitiligo, scars, beauty marks, only when clearly visible
- build: muscle tone only (athletic, muscular, toned), and only when clearly so; body size
  (slim, curvy, plus size) is judged separately. body.height.look (tall, average, short) only
  from full-body shots
- tattoos (yes or no, from what the photos show), and when yes: tattoo.placement (arm,
  sleeve, hand, neck, face, back, leg, ...), tattoo.size (small, medium, large),
  tattoo.visibility (always visible, covered by clothing). The same for piercings and
  piercing.placement. Never write \"none visible\" as a placement: write tattoos no.
- glasses (glasses or none: clear prescription glasses only), eye.color (only from a clear
  close-up, confidence at most 0.6)
- look.style (editorial, commercial, edgy, classic, sporty, natural, glamour, alternative,
  streetwear, business), vibe (friendly, serious, intense, playful, warm, cool)
- skill from activity photos: what they are doing (surfing, horse riding, boxing, yoga)
Whenever the face or body is visible, ALWAYS include hair.color, hair.length, hair.texture,
facial.hair, face.lips, face.eyebrows and look.style, even when they look
ordinary: \"medium\" is a value too, and a search can only find what was written down.
Leave out nose size, nose width, body size and what they wear: they are judged separately.
Confidence: about 0.9 when every photo shows it, about 0.6 when most do, 0.4 or lower when only
one styled shot shows it. Evidence names the photo labels.

NEVER describe ethnicity, race or skin colour, age, religion, health, disability, sexuality,
body weight beyond the neutral build values above, or attractiveness. Those are not visible
facts about a person, and a search must never rank on them from a photo.";

/// Nose size gets its own call. Asked among thirty other traits, the model writes "medium" for
/// every nose; asked alone, to compare proportions on a scale, it tells small from large.
const NOSE: &str = "You judge one feature for a casting database: the talent's NOSE, relative
to their own face. Compare, don't give an overall impression:
1. WIDTH: the width across the nostrils against the gap between the inner corners of the eyes.
   About equal is average; clearly narrower is narrow; clearly wider is wide.
2. LENGTH: from between the brows to the tip, against the distance from the tip to the chin.
   About equal is average; clearly shorter is short; clearly longer is long.
3. PROJECTION in a side or three-quarter view: how far it stands out from the face.
Then rate the overall size from 1 to 5: 1 very small, 2 small, 3 average, 4 large, 5 very large.
Be decisive and neutral: nose size is a casting fact like height, not a judgement of looks. A
prominent nose is an asset for character roles, a small one for beauty work, and a caster needs
both written down honestly. Among adults about a third of noses are smaller than average and a
third larger, so use 3 only when the nose really sits in the middle. If no photo shows the face
well enough to judge, set size to null.
Reply with only a JSON object:
{\"width\": \"narrow\"|\"average\"|\"wide\", \"length\": \"short\"|\"average\"|\"long\",
 \"projection\": \"low\"|\"average\"|\"high\", \"size\": 1-5 or null}";

/// What the talent wears gets its own call too, photo by photo: a talent may wear shorts in one
/// shot and a suit in another, and each is a fact a caster can ask for.
const OUTFIT: &str = "INPUT: photos of ONE talent, numbered. Record what they WEAR in them, so
a caster asking for \"a man wearing shorts\" or \"someone in a suit\" can find them.
Facets:
- wearing.top: t-shirt, shirt, blouse, polo, sweater, hoodie, tank top, crop top, jacket,
  blazer, coat, ...
- wearing.bottom: jeans, trousers, shorts, skirt, leggings, joggers, ...
- wearing.outfit, for a whole look: suit, dress, swimwear, sportswear, uniform, workwear,
  costume, evening wear, overalls, ...
- wearing.footwear, only when the feet show: sneakers, boots, heels, sandals, dress shoes,
  barefoot, ...
- wearing.accessory: sunglasses, hat, cap, beanie, scarf, tie, necklace, earrings, watch, bag,
  headphones, gloves, ...
Value: the plain garment word, with its colour when clear (\"white shirt\", \"blue jeans\",
\"black suit\"); never a brand. One item per trait. When the same item shows in several
photos, write it once and name every photo in evidence (\"photos 2 and 5\").
Only what is clearly visible: confidence 0.9 when the item is clearly seen, 0.6 when partly.
Clear prescription glasses are not recorded here. Never describe the body, how revealing an
outfit is, or attractiveness, and never name a garment by religion or culture: leave out any
garment worn mainly for religious reasons. Every trait has kind \"appearance\".";

/// Body size gets its own call too. Among thirty traits the model never wrote "curvy" or
/// "plus size"; asked alone on a scale it agreed with talents' stated clothing sizes.
const BODY: &str = "You judge one fact for a casting database: the talent's BODY SIZE, from
photos where the body shows. Rate it from 1 to 5: 1 very slim, 2 slim, 3 average, 4 curvy or
fuller figure, 5 plus size. Be decisive and neutral: body size is a casting fact like clothing
size, not a judgement of looks. Curvy and plus-size talents are booked specifically for it, and a
caster needs it written down honestly. Judge the overall frame and proportions, not muscle tone.
If no photo shows enough of the body to judge (only a face), set size to null. Say which photos
you judged from.
Reply with only a JSON object: {\"size\": 1-5 or null, \"photos\": [numbers]}";

/// Photos sent for body size: the profile picture and the next three, where full and half-body
/// shots usually are.
const BODY_PHOTOS: usize = 4;

/// Photos sent for the nose: the profile picture and the next two, where the face is largest.
const NOSE_PHOTOS: usize = 3;

const SYNONYMS: &str = "You tidy a vocabulary used to describe talents for casting search.
You get one facet and the values in use for it. Group ONLY values that are the same thing
written differently: spelling variants (\"blond\", \"blonde\"; \"grey\", \"gray\"), singular
and plural, a translation, or an exact synonym (\"ginger\", \"red\" for hair colour).
The test: a casting director asking for either value would accept every talent holding the
other, in BOTH directions. If one value is broader, narrower, more specific, or a related
activity, they are different. All of these are DIFFERENT and must never be grouped:
\"short\" and \"very short\"; \"dark blonde\" and \"blonde\"; \"fashion\" and \"runway\";
\"meditate\" and \"yoga\"; \"free running\" and \"running\"; \"voice acting\" and \"singing\";
\"75b\" and \"b\" (a size with its band is not the bare cup).
When in any doubt, leave them apart: a wrong merge loses information for good.
For each group, \"keep\" is the clearest common English spelling, taken from the values.
Leave out values that have no exact equivalent. Most facets have no groups at all.
Reply with only a JSON object: {\"groups\": [{\"keep\": \"...\", \"merge\": [\"...\"]}]}";

const SAME_THING: &str = "You check one proposed merge in a casting vocabulary. Two values of one
facet may be merged only if they are the same thing written differently: a spelling variant,
singular or plural, a translation, or an exact synonym, such that a casting director asking for
either would accept a talent holding the other, in both directions. A broader or narrower value,
a related activity, or the same item with extra detail is NOT the same thing.
Reply with only a JSON object: {\"same\": true} or {\"same\": false}";

#[derive(Deserialize)]
struct Verdict {
    #[serde(default)]
    same: bool,
}

#[derive(Deserialize)]
struct Groups {
    #[serde(default)]
    groups: Vec<crate::discovery::entities::SynonymGroup>,
}

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    traits: Vec<Value>,
}

/// Reads characteristics, professional background and photos with a language model.
#[derive(Clone, Copy)]
pub struct LanguageModelTraitExtractor;

impl TraitExtractor for LanguageModelTraitExtractor {
    async fn characteristics(
        &self,
        characteristics: &Map<String, Value>,
        vocabulary: &TraitVocabulary,
    ) -> laravel::Result<Vec<Trait>> {
        let input = Value::Object(characteristics.clone()).to_string();

        ask(CHARACTERISTICS, vocabulary, &input, &[]).await
    }

    async fn professional(
        &self,
        sections: &OnboardingSections,
        vocabulary: &TraitVocabulary,
    ) -> laravel::Result<Vec<Trait>> {
        let input = json!({
            "experience_tags": sections.professional.experience,
            "profession_tags": sections.professional.professions,
            "other_categories": sections.professional.other_categories,
            "skill_tags_for_context": sections.skills,
        })
        .to_string();

        ask(PROFESSIONAL, vocabulary, &input, &[]).await
    }

    async fn synonyms(
        &self,
        facet: &str,
        values: &[String],
    ) -> laravel::Result<Vec<crate::discovery::entities::SynonymGroup>> {
        let input = json!({ "facet": facet, "values": values }).to_string();
        let reply: Groups = serde_json::from_value(complete_json(SYNONYMS, &input, &[]).await?)?;

        // Each proposed member must pass a second, independent check on its own. A merge can't
        // be undone, so one confident "yes" is not enough.
        let mut confirmed = Vec::new();

        for mut group in reply.groups {
            let mut kept = Vec::new();

            for member in group.merge {
                let question =
                    json!({ "facet": facet, "a": group.keep, "b": member }).to_string();
                let verdict: Verdict =
                    serde_json::from_value(complete_json(SAME_THING, &question, &[]).await?)?;

                if verdict.same {
                    kept.push(member);
                }
            }

            if !kept.is_empty() {
                group.merge = kept;
                confirmed.push(group);
            }
        }

        Ok(confirmed)
    }

    async fn photos(
        &self,
        photos: &[LabelledPhoto],
        vocabulary: &TraitVocabulary,
    ) -> laravel::Result<Vec<Trait>> {
        let cdn = laravel::config().section::<Ai>().photo_cdn_url.clone();

        let downloads = join_all(
            photos
                .iter()
                .map(|photo| download(format!("{cdn}{}{TRANSFORM}", photo.path))),
        )
        .await;

        let images: Vec<Image> = photos
            .iter()
            .zip(downloads)
            // Numbered before dropping failed downloads, so "photo 5" in evidence is always the
            // fifth photo listed for the talent.
            .enumerate()
            .filter_map(|(n, (photo, data))| data.map(|data_url| (n, photo.label, data_url)))
            .map(|(n, label, data_url)| Image {
                caption: format!("Photo {} ({label}):", n + 1),
                data_url,
            })
            .collect();

        if images.is_empty() {
            return Err(laravel::Error::msg("none of the talent's photos could be downloaded"));
        }

        read_images(&images, vocabulary, Outfits::Read).await
    }
}

impl PhotoReader for LanguageModelTraitExtractor {
    /// A caster's reference photo, read with the same prompts as a talent's own photos, so the
    /// traits it yields are the ones talents are described in.
    async fn read(&self, data_url: &str, vocabulary: &TraitVocabulary) -> laravel::Result<Vec<Trait>> {
        let image = Image {
            caption: "Photo 1 (reference photo):".into(),
            data_url: data_url.to_string(),
        };

        // What a reference photo's model happens to wear is not what the caster is casting.
        read_images(&[image], vocabulary, Outfits::Skip).await
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Outfits {
    Read,
    Skip,
}

/// The photo prompt, the separate nose reading and the outfit reading, over the same images.
async fn read_images(
    images: &[Image],
    vocabulary: &TraitVocabulary,
    outfits: Outfits,
) -> laravel::Result<Vec<Trait>> {
    let faces = &images[..images.len().min(NOSE_PHOTOS)];
    let bodies = &images[..images.len().min(BODY_PHOTOS)];

    let (described, nose, worn, body) = laravel::task::join!(
        ask(
            PHOTOS,
            vocabulary,
            "Describe this talent from the photos above.",
            images,
        ),
        complete_json(NOSE, "Judge the nose. JSON only.", faces),
        async {
            match outfits {
                Outfits::Read => Some(
                    // No registry here: listed garments with colours anchor the model ("gray
                    // tie" was written for a red one). Garment words need no help with spelling.
                    ask(
                        OUTFIT,
                        &TraitVocabulary::default(),
                        "Record what this talent wears in the photos above.",
                        images,
                    )
                    .await,
                ),
                Outfits::Skip => None,
            }
        },
        complete_json(BODY, "Judge the body size. JSON only.", bodies),
    );


    // Clothing comes only from the outfit reading, which looks at it photo by photo.
    let mut traits: Vec<Trait> = described?
        .into_iter()
        .filter(|t| {
            let facet = crate::discovery::entities::facet_key(&t.facet);
            let value = crate::discovery::entities::value_key(&t.value);

            // Build is muscle tone only; size comes from the body reading, so the two never
            // disagree ("build: slim" beside "body size: average").
            !facet.starts_with("wearing.")
                && (facet != "build" || matches!(value.as_str(), "athletic" | "muscular" | "toned"))
        })
        .collect();

    // Outfits are extras like the nose: a failed call costs only them. Only `wearing.*` is kept
    // from this call, so it can never restate the face or body.
    match worn {
        Some(Ok(worn)) => traits.extend(worn.into_iter().filter(|t| {
            crate::discovery::entities::facet_key(&t.facet).starts_with("wearing.")
        })),
        Some(Err(error)) => tracing::warn!(%error, "outfit reading failed"),
        None => {}
    }

    // The nose is an extra: a failed call costs only the nose, not the photo section.
    match nose {
        Ok(reading) => traits.extend(
            serde_json::from_value::<NoseReading>(reading)
                .unwrap_or_default()
                .traits(&format!("proportions compared in photos 1-{}", faces.len())),
        ),
        Err(error) => tracing::warn!(%error, "nose reading failed"),
    }

    // Body size, like the nose, costs only itself when its call fails.
    match body {
        Ok(reading) => {
            let reading: BodyReading = serde_json::from_value(reading).unwrap_or_default();
            traits.extend(reading.traits());
        }
        Err(error) => tracing::warn!(%error, "body size reading failed"),
    }

    Ok(traits)
}

async fn ask(
    instructions: &str,
    vocabulary: &TraitVocabulary,
    input: &str,
    images: &[Image],
) -> laravel::Result<Vec<Trait>> {
    let registry = if vocabulary.is_empty() {
        "(none listed: write what you see)".to_string()
    } else {
        vocabulary.describe()
    };
    let system = format!("{SHARED}\n\n{instructions}\n\nREGISTRY, facet (kind): values:\n{registry}");

    let reply: Reply = serde_json::from_value(complete_json(&system, input, images).await?)?;

    // One malformed trait costs only itself, not the section.
    Ok(reply
        .traits
        .into_iter()
        .filter_map(|value| serde_json::from_value::<Trait>(value).ok())
        .collect())
}
