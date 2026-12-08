use app::discovery::entities::{Candidate, Preferences, Talent, Weights, fuse, fuse_preferring};

fn talent(id: i64) -> Talent {
    Talent {
        id,
        name: format!("Talent {id}"),
        gender: None,
        age: None,
        height: None,
        country: None,
        city: None,
        hair_color: None,
        eye_color: None,
        tag_text: String::new(),
        profile: String::new(),
        profile_picture: None,
    }
}

fn candidate(id: i64, text_score: f64, distance: f64) -> Candidate {
    Candidate {
        talent: talent(id),
        text_score,
        distance,
        photo_distance: None,
    }
}

fn pictured(id: i64, distance: f64, photo_distance: Option<f64>) -> Candidate {
    Candidate {
        photo_distance,
        ..candidate(id, 0.0, distance)
    }
}

#[test]
fn the_best_match_is_always_one_hundred_percent() {
    let ranked = fuse(
        vec![candidate(1, 0.5, 0.2), candidate(2, 0.1, 0.9)],
        Weights::default(),
        10,
    );

    assert_eq!(ranked[0].match_percent, 100);
    assert!(ranked[1].match_percent < 100);
}

#[test]
fn meaning_outranks_keywords_at_the_default_weights() {
    let ranked = fuse(
        vec![candidate(1, 0.0, 0.05), candidate(2, 1.0, 0.95)],
        Weights::default(),
        10,
    );

    assert_eq!(
        ranked[0].talent.id, 1,
        "semantic weight is 1.5 against 1.0 for text"
    );
}

#[test]
fn weights_shift_the_order() {
    let candidates = vec![candidate(1, 0.0, 0.05), candidate(2, 1.0, 0.95)];

    let keyword_led = fuse(
        candidates.clone(),
        Weights {
            text: 10.0,
            semantic: 1.0,
            photo: 0.0,
            preference: 0.0,
            completeness: 0.0,
            traits: 0.0,
        },
        10,
    );

    assert_eq!(
        keyword_led[0].talent.id, 2,
        "a heavy text weight puts the keyword match first"
    );
}

#[test]
fn text_relevance_is_normalised_against_the_best_in_the_set() {
    let ranked = fuse(
        vec![candidate(1, 0.004, 0.5), candidate(2, 0.001, 0.5)],
        Weights {
            text: 1.0,
            semantic: 0.0,
            photo: 0.0,
            preference: 0.0,
            completeness: 0.0,
            traits: 0.0,
        },
        10,
    );

    assert_eq!(ranked[0].match_percent, 100);
    assert_eq!(ranked[1].match_percent, 25, "0.001 of 0.004 is a quarter");
}

#[test]
fn an_empty_candidate_set_ranks_nobody() {
    assert!(fuse(vec![], Weights::default(), 10).is_empty());
}

#[test]
fn the_limit_is_respected() {
    let candidates = (1..=50).map(|n| candidate(n, 0.5, 0.5)).collect();

    assert_eq!(fuse(candidates, Weights::default(), 24).len(), 24);
}

#[test]
fn a_distance_beyond_one_never_scores_negative() {
    let ranked = fuse(vec![candidate(1, 0.0, 1.8)], Weights::default(), 10);

    assert!(ranked[0].semantic_part >= 0.0);
}

#[test]
fn a_fuller_profile_outranks_a_sparse_one_at_equal_relevance() {
    let sparse = Candidate {
        talent: talent(1),
        text_score: 1.0,
        distance: 0.2,
        photo_distance: None,
    };
    let full = Candidate {
        talent: Talent {
            gender: Some("female".into()),
            age: Some(28),
            height: Some(176.0),
            country: Some("Belgium".into()),
            city: Some("Brussels".into()),
            hair_color: Some("blond".into()),
            eye_color: Some("blue".into()),
            profile_picture: Some("a.jpg".into()),
            tag_text: "Fashion".into(),
            ..talent(2)
        },
        text_score: 1.0,
        distance: 0.2,
        photo_distance: None,
    };

    let ranked = fuse(vec![sparse, full], Weights::default(), 10);

    assert_eq!(ranked[0].talent.id, 2);
    assert!(ranked[0].completeness_part > ranked[1].completeness_part);
}

#[test]
fn an_unranked_set_is_marked_and_scores_nothing() {
    let unranked = vec![Candidate {
        talent: talent(1),
        text_score: 0.0,
        distance: 1.0,
        photo_distance: None,
    }];

    let result = fuse(unranked, Weights::default(), 10);

    assert!(!result[0].ranked);
    assert_eq!(result[0].completeness_part, 0.0);
}

#[test]
fn a_photo_that_looks_the_part_breaks_a_tie_on_text() {
    let ranked = fuse(
        vec![
            pictured(1, 0.4, Some(0.80)),
            pictured(2, 0.4, Some(0.70)),
        ],
        Weights::default(),
        10,
    );

    assert_eq!(ranked[0].talent.id, 2, "the closer photo leads");
    assert!(ranked[0].photo_part > ranked[1].photo_part);
}

#[test]
fn photo_similarity_is_rescaled_across_the_set() {
    let ranked = fuse(
        vec![
            pictured(1, 0.4, Some(0.70)),
            pictured(2, 0.4, Some(0.75)),
            pictured(3, 0.4, Some(0.80)),
        ],
        Weights {
            text: 0.0,
            semantic: 0.0,
            photo: 1.0,
            preference: 0.0,
            completeness: 0.0,
            traits: 0.0,
        },
        10,
    );

    assert_eq!(ranked[0].photo_part, 1.0, "the best photo gets the full weight");
    assert_eq!(ranked[1].photo_part, 0.5);
    assert_eq!(ranked[2].photo_part, 0.0, "the worst photo gets none");
}

#[test]
fn a_missing_photo_scores_the_set_mean_not_zero() {
    let ranked = fuse(
        vec![
            pictured(1, 0.4, Some(0.70)),
            pictured(2, 0.4, Some(0.80)),
            pictured(3, 0.4, None),
        ],
        Weights {
            text: 0.0,
            semantic: 0.0,
            photo: 1.0,
            preference: 0.0,
            completeness: 0.0,
            traits: 0.0,
        },
        10,
    );

    let photoless = ranked.iter().find(|t| t.talent.id == 3).unwrap();

    assert_eq!(photoless.photo_part, 0.5, "mean of 1.0 and 0.0");
}

#[test]
fn a_zero_photo_weight_ignores_photos() {
    let ranked = fuse(
        vec![
            pictured(1, 0.3, Some(0.90)),
            pictured(2, 0.4, Some(0.10)),
        ],
        Weights {
            photo: 0.0,
            ..Weights::default()
        },
        10,
    );

    assert_eq!(ranked[0].talent.id, 1, "text meaning alone decides");
    assert!(ranked.iter().all(|t| t.photo_part == 0.0));
}

#[test]
fn photos_alone_make_a_set_ranked() {
    let ranked = fuse(vec![pictured(1, 1.0, Some(0.5))], Weights::default(), 10);

    assert!(ranked[0].ranked);
}

#[test]
fn a_preferred_trait_lifts_a_talent_without_excluding_others() {
    let bald = Candidate {
        talent: Talent {
            hair_color: Some("none".into()),
            ..talent(1)
        },
        ..candidate(1, 0.0, 0.30)
    };
    let haired = Candidate {
        talent: Talent {
            hair_color: Some("black".into()),
            ..talent(2)
        },
        ..candidate(2, 0.0, 0.25)
    };
    let prefer = Preferences {
        hair_color: Some("none".into()),
        eye_color: None,
    };

    let ranked = fuse_preferring(vec![haired, bald], Weights::default(), &prefer, 10);

    assert_eq!(ranked[0].talent.id, 1, "the bald talent outranks a slightly closer text match");
    assert_eq!(ranked[0].preference_part, Weights::default().preference);
    assert_eq!(ranked.len(), 2, "a preference never excludes");
    assert_eq!(ranked[1].preference_part, 0.0);
}

#[test]
fn plain_fuse_applies_no_preference() {
    let ranked = fuse(vec![candidate(1, 1.0, 0.2)], Weights::default(), 10);

    assert_eq!(ranked[0].preference_part, 0.0);
}
