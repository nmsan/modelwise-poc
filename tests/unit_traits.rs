use app::discovery::entities::{
    TraitFilter, HeldTrait, OnboardingSections, RegistryMatch, ResolvedRequirement, Section, Strength, Trait,
    TraitKind, TraitRequirement, facet_key, score_traits, value_key,
};

fn requirement(facet: &str, value: &str, strength: Strength, ids: &[i64]) -> ResolvedRequirement {
    ResolvedRequirement {
        requirement: TraitRequirement {
            facet: facet.into(),
            value: value.into(),
            strength,
            group: None,
        },
        matches: ids
            .iter()
            .map(|&id| RegistryMatch {
                trait_id: id,
                facet: facet.into(),
                value: value.into(),
                similarity: 1.0,
            })
            .collect(),
    }
}

fn held(id: i64, confidence: f64) -> HeldTrait {
    HeldTrait {
        trait_id: id,
        confidence,
        self_reported: false,
        section: "photos".into(),
    }
}

#[test]
fn keys_are_canonical() {
    assert_eq!(facet_key("Hair Colour"), "hair.color");
    assert_eq!(facet_key("face_nose"), "face.nose");
    assert_eq!(value_key("Surf 🏄"), "surf");
    assert_eq!(value_key("  Strawberry   Blonde "), "strawberry blonde");
}

#[test]
fn a_talent_meeting_every_requirement_scores_one() {
    let requirements = [
        requirement("face.nose", "small", Strength::Prefer, &[1]),
        requirement("hair.length", "shaved", Strength::Prefer, &[2]),
    ];

    let score = score_traits(&requirements, &[held(1, 1.0), held(2, 1.0)]);

    assert!((score.score - 1.0).abs() < 1e-9);
    assert_eq!(score.matched.len(), 2);
}

#[test]
fn a_missing_trait_is_neutral_and_confidence_scales_a_match() {
    let requirements = [
        requirement("face.nose", "small", Strength::Prefer, &[1]),
        requirement("hair.length", "shaved", Strength::Prefer, &[2]),
    ];

    let half = score_traits(&requirements, &[held(1, 1.0)]);
    let unsure = score_traits(&requirements, &[held(1, 0.5)]);
    let none = score_traits(&requirements, &[]);

    assert!((half.score - 0.5).abs() < 1e-9);
    assert!((unsure.score - 0.25).abs() < 1e-9);
    assert_eq!(none.score, 0.0, "holding nothing asked for is neutral, never negative");
}

#[test]
fn an_avoided_trait_counts_against() {
    let requirements = [
        requirement("gender", "male", Strength::Must, &[1]),
        requirement("tattoos", "yes", Strength::Avoid, &[9]),
    ];

    let clean = score_traits(&requirements, &[held(1, 1.0)]);
    let tattooed = score_traits(&requirements, &[held(1, 1.0), held(9, 1.0)]);

    assert!(tattooed.score < clean.score);
    assert_eq!(tattooed.avoided.len(), 1);
}

#[test]
fn analyzer_output_is_normalized_and_empty_values_dropped() {
    let raw: Trait = serde_json::from_value(serde_json::json!({
        "facet": "Hair Colour", "value": "Dark Blonde", "kind": "profession", "confidence": 1.4
    }))
    .unwrap();

    let normalized = raw.normalized(Section::Photos).unwrap();

    assert_eq!(normalized.facet, "hair.color");
    assert_eq!(normalized.value, "dark blonde");
    assert_eq!(normalized.kind, TraitKind::Experience, "an unknown kind maps, never drops");
    assert_eq!(normalized.confidence, 1.0);

    let unknown: Trait =
        serde_json::from_value(serde_json::json!({ "facet": "eye.color", "value": "unknown" }))
            .unwrap();
    assert!(unknown.normalized(Section::Photos).is_none());
}

#[test]
fn onboarding_reads_structured_sections_without_ai() {
    let sections: OnboardingSections = serde_json::from_value(serde_json::json!({
        "personal": { "gender": "male", "age": 31, "city": "Ghent", "country": "Belgium" },
        "skills": ["Surf 🏄", "Boxing 🥊"],
        "socials": { "instagram": true, "tiktok": 0, "website": null, "showreel": 1 },
        "exclusive_countries": null,
        "professional": { "experience": null, "professions": ["Acting"], "other_categories": null },
        "photos": { "profile": "profile_pictures/x", "portfolio": ["photos/a", "photos/b"],
                    "activities": null, "tattoos": null, "piercings": null },
        "characteristics": { "hair_color": "Other", "hair_color_other": "salt and pepper" }
    }))
    .unwrap();

    let skills: Vec<String> = sections.skill_traits().into_iter().map(|t| t.value).collect();
    assert_eq!(skills, ["surf", "boxing"]);

    let socials: Vec<String> = sections.social_traits().into_iter().map(|t| t.value).collect();
    assert_eq!(socials, ["instagram", "showreel"]);

    let personal: Vec<(String, String)> = sections
        .personal_traits()
        .into_iter()
        .map(|t| (t.facet, t.value))
        .collect();
    assert!(personal.contains(&("age.band".into(), "25-34".into())));

    assert!(sections.adult());
    assert!(sections.has_characteristics());
    assert!(sections.has_professional_background());
    assert_eq!(sections.photos.for_analysis(8)[0].label, "profile picture");
    assert_eq!(sections.photos.for_analysis(8).len(), 3);
}

#[test]
fn minors_photos_are_never_analyzed() {
    let sections: OnboardingSections = serde_json::from_value(serde_json::json!({
        "personal": { "age": 15 },
        "photos": { "profile": "profile_pictures/x" }
    }))
    .unwrap();

    assert!(!sections.adult());
}

#[test]
fn photos_never_set_stated_or_sensitive_facts() {
    for facet in ["gender", "age.band", "ethnicity", "look.type", "skin.tone"] {
        let t = Trait::new(facet, "anything", TraitKind::Fact, Section::Photos);
        assert!(t.normalized(Section::Photos).is_none(), "{facet} from a photo");
    }

    let hair = Trait::new("hair.color", "red", TraitKind::Appearance, Section::Photos);
    assert!(hair.normalized(Section::Photos).is_some());
}

#[test]
fn a_colour_the_registry_knows_becomes_a_preference() {
    let mut intent = app::discovery::entities::Intent {
        hair_color: Some("strawberry blonde".into()),
        eye_color: Some("violet".into()),
        ..Default::default()
    };

    intent.soften_colours(|facet, value| facet == "hair.color" && value == "strawberry blonde");

    assert_eq!(intent.hair_color, None, "no longer filters on the raw column");
    assert_eq!(intent.prefer.hair_color.as_deref(), Some("strawberry blonde"));
    assert_eq!(intent.eye_color.as_deref(), Some("violet"), "unknown colours still filter");
}

#[test]
fn avoiding_an_absence_is_read_as_wanting_it() {
    let double = TraitRequirement {
        facet: "tattoo.placement".into(),
        value: "none visible".into(),
        strength: Strength::Avoid,
        group: None,
    }
    .normalized()
    .unwrap();
    assert_eq!(double.strength, Strength::Prefer);

    let no = TraitRequirement {
        facet: "tattoos".into(),
        value: "no".into(),
        strength: Strength::Avoid,
        group: None,
    }
    .normalized()
    .unwrap();
    assert_eq!((no.value.as_str(), no.strength), ("yes", Strength::Avoid));
}

#[test]
fn a_hard_colour_is_also_a_trait_requirement() {
    let mut intent = app::discovery::entities::Intent {
        hair_color: Some("None".into()),
        ..Default::default()
    };

    intent.colours_as_traits();
    intent.colours_as_traits();

    assert_eq!(intent.traits.len(), 1, "added once");
    assert_eq!(intent.traits[0].facet, "hair.color");
    assert_eq!(intent.traits[0].value, "none");
}

#[test]
fn grouped_requirements_are_alternatives_and_column_facets_are_left_out() {
    let mut shaved = requirement("hair.length", "shaved", Strength::Must, &[1]);
    shaved.requirement.group = Some("bald".into());
    let mut bald = requirement("hair.style", "bald", Strength::Must, &[2]);
    bald.requirement.group = Some("bald".into());

    let filter = TraitFilter::from(
        &[
            shaved,
            bald,
            requirement("gender", "male", Strength::Must, &[3]),
            requirement("face.nose", "small", Strength::Prefer, &[4]),
            requirement("tattoos", "yes", Strength::Avoid, &[5]),
        ],
        |facet| facet == "gender",
    );

    assert_eq!(filter.required.len(), 1, "one look, two ways to have it; gender left to the column");
    assert_eq!(filter.required[0].trait_ids, [1, 2]);
    assert_eq!(filter.ruled_out, [5]);
    assert!(filter.unknown().is_empty());
}

#[test]
fn a_required_look_nobody_has_is_reported() {
    let filter = TraitFilter::from(
        &[requirement("eye.color", "violet", Strength::Must, &[])],
        |_| false,
    );

    assert_eq!(filter.unknown(), ["eye color: violet"]);
}

#[test]
fn a_wish_the_column_decides_is_left_to_the_column_whole() {
    let mut ethnicity = requirement("ethnicity", "white", Strength::Must, &[1]);
    ethnicity.requirement.group = Some("white skin".into());
    let mut look = requirement("look.type", "white", Strength::Must, &[2]);
    look.requirement.group = Some("white skin".into());

    let filter = TraitFilter::from(&[ethnicity, look], |facet| facet == "ethnicity");

    assert!(filter.is_empty(), "the ethnicity column covers every talent, analyzed or not");
}

#[test]
fn a_colour_that_is_one_way_of_a_wish_stops_filtering_on_its_own() {
    let mut intent = app::discovery::entities::Intent {
        hair_color: Some("None".into()),
        traits: vec![TraitRequirement {
            facet: "hair.color".into(),
            value: "none".into(),
            strength: Strength::Must,
            group: Some("bald".into()),
        }],
        ..Default::default()
    };

    intent.release_grouped_colours();

    assert_eq!(intent.hair_color, None);
}

#[test]
fn a_nose_reading_becomes_size_and_width_traits() {
    use app::discovery::entities::NoseReading;

    let small: NoseReading =
        serde_json::from_value(serde_json::json!({ "width": "narrow", "size": "2" })).unwrap();
    let traits = small.traits("photos 1-3");
    assert_eq!((traits[0].facet.as_str(), traits[0].value.as_str()), ("face.nose.size", "small"));
    assert_eq!(traits[0].confidence, 0.6, "one step from the middle is only just small");
    assert_eq!(traits[1].value, "narrow");

    let unseen: NoseReading = serde_json::from_value(serde_json::json!({ "size": null })).unwrap();
    assert!(unseen.traits("").is_empty());
}

#[test]
fn typed_words_win_over_what_a_photo_shows() {
    let mut intent = app::discovery::entities::Intent {
        traits: vec![TraitRequirement {
            facet: "hair.length".into(),
            value: "long".into(),
            strength: Strength::Must,
            group: None,
        }],
        ..Default::default()
    };
    let pictured = [
        Trait::new("hair.length", "short", TraitKind::Appearance, Section::Photos),
        Trait::new("facial.hair", "full beard", TraitKind::Appearance, Section::Photos),
    ];

    intent.prefer_pictured(&pictured);

    let read: Vec<(&str, &str, Strength)> = intent
        .traits
        .iter()
        .map(|t| (t.facet.as_str(), t.value.as_str(), t.strength))
        .collect();
    assert_eq!(
        read,
        [("hair.length", "long", Strength::Must), ("facial.hair", "full beard", Strength::Prefer)]
    );
}
