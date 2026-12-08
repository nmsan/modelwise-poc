use app::discovery::entities::{Intent, Look, Preferences};

fn parsed() -> Intent {
    Intent {
        terms: "bald man".into(),
        parsed: true,
        ..Intent::default()
    }
}

#[test]
fn keywords_are_matched_as_alternatives() {
    let intent = Intent {
        keywords: vec!["bald".into(), " shaved ".into(), "".into()],
        ..parsed()
    };

    assert_eq!(intent.keyword_query(), "bald or shaved");
}

#[test]
fn a_parsed_phrase_with_no_keywords_skips_keyword_search() {
    assert_eq!(parsed().keyword_query(), "", "filler words must not match everyone");
}

#[test]
fn an_unparsed_phrase_searches_its_own_words() {
    assert_eq!(Intent::unparsed("surfer look").keyword_query(), "surfer look");
}

#[test]
fn each_engine_falls_back_to_the_summary() {
    let intent = parsed();

    assert_eq!(intent.meaning_query(), "bald man");
    assert_eq!(intent.photo_query(), "bald man");
}

#[test]
fn each_engine_gets_its_own_query_when_the_parser_writes_one() {
    let intent = Intent {
        meaning: "bald, shaved head".into(),
        photo: "portrait of a bald man".into(),
        ..parsed()
    };

    assert_eq!(intent.meaning_query(), "bald, shaved head");
    assert_eq!(intent.photo_query(), "portrait of a bald man");
}

#[test]
fn the_photo_query_prefers_the_meaning_over_the_summary() {
    let intent = Intent {
        meaning: "bald, shaved head".into(),
        ..parsed()
    };

    assert_eq!(intent.photo_query(), "bald, shaved head");
}

#[test]
fn a_preference_is_met_by_a_record_that_contains_it() {
    let blond = Preferences {
        hair_color: Some("Blond".into()),
        eye_color: None,
    };

    assert_eq!(blond.met_by(Some("dark blond"), None), 1.0);
    assert_eq!(blond.met_by(Some("brown"), None), 0.0);
    assert_eq!(blond.met_by(None, None), 0.0, "an empty record meets nothing");
}

#[test]
fn preferences_are_met_in_part() {
    let both = Preferences {
        hair_color: Some("none".into()),
        eye_color: Some("blue".into()),
    };

    assert_eq!(both.met_by(Some("none"), Some("brown")), 0.5);
}

#[test]
fn no_preference_boosts_nobody() {
    assert_eq!(Preferences::default().met_by(Some("none"), Some("blue")), 0.0);
}

#[test]
fn the_parsers_reply_reads_into_an_intent() {
    let intent: Intent = serde_json::from_str(
        r#"{"terms":"bald man","keywords":["bald"],"meaning":"bald, shaved head",
            "photo":"portrait of a bald man","look":"high",
            "prefer":{"hair_color":"none","eye_color":null},"gender":"male"}"#,
    )
    .unwrap();

    assert_eq!(intent.look, Look::High);
    assert_eq!(intent.prefer.hair_color.as_deref(), Some("none"));
    assert_eq!(intent.gender.as_deref(), Some("male"));
}

#[test]
fn an_older_reply_without_the_new_fields_still_reads() {
    let intent: Intent = serde_json::from_str(r#"{"terms":"edgy","gender":null}"#).unwrap();

    assert_eq!(intent.look, Look::Normal);
    assert!(intent.prefer.is_empty());
    assert!(intent.keywords.is_empty());
}

#[test]
fn appearance_requests_lean_on_photos() {
    assert!(Look::High.photo_factor() > Look::Normal.photo_factor());
    assert!(Look::Low.photo_factor() < Look::Normal.photo_factor());
}

#[test]
fn the_height_column_decides_height_traits() {
    let intent = Intent { height_min: Some(185.0), ..Intent::default() };

    assert!(intent.column_decides("height.min"));
    assert!(intent.column_decides("height"));
    assert!(!Intent::default().column_decides("height.min"));
}

#[test]
fn a_tattoo_column_set_against_its_own_trait_follows_the_trait() {
    use app::discovery::entities::{Strength, TraitRequirement};

    let mut intent = Intent {
        tattoos: Some(true),
        traits: vec![TraitRequirement {
            facet: "tattoos".into(),
            value: "yes".into(),
            strength: Strength::Avoid,
            group: None,
        }],
        ..parsed()
    };
    intent.normalize_traits();

    assert_eq!(intent.tattoos, Some(false));
}
