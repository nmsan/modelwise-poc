use app::modules::discovery::entities::{Candidate, Talent, Weights, fuse};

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
            completeness: 0.0,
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
            completeness: 0.0,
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
    }];

    let result = fuse(unranked, Weights::default(), 10);

    assert!(!result[0].ranked);
    assert_eq!(result[0].completeness_part, 0.0);
}
