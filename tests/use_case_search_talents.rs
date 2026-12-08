use app::discovery::entities::{Facets, Intent, Look, Preferences, Talent, Weights};
use app::discovery::testing::{
    FakeEmbedder, FakePhotoEmbedder, FakeQueryParser, FakeTalentRepository,
};
use app::discovery::use_cases::{SearchTalentsAction, SearchTalentsCommand};

fn roster() -> Vec<Talent> {
    (1..=5)
        .map(|id| Talent {
            id,
            name: format!("Talent {id}"),
            gender: Some("female".into()),
            age: Some(20 + id as i32),
            height: Some(170.0 + id as f64),
            country: Some("Belgium".into()),
            city: None,
            hair_color: None,
            eye_color: None,
            tag_text: "Fashion".into(),
            profile: "Female, 25 years old".into(),
            profile_picture: None,
        })
        .collect()
}

fn pictured_roster() -> Vec<Talent> {
    roster()
        .into_iter()
        .map(|talent| Talent {
            profile_picture: Some(format!("profile_pictures/{}", talent.id)),
            ..talent
        })
        .collect()
}

fn described(terms: &str) -> FakeQueryParser {
    FakeQueryParser {
        intent: Intent {
            terms: terms.into(),
            parsed: true,
            ..Intent::default()
        },
    }
}

fn command(phrase: &str) -> SearchTalentsCommand {
    SearchTalentsCommand {
        phrase: phrase.into(),
        facets: Facets::default(),
        weights: Weights::default(),
        limit: 24,
        photo: None,
    }
}

#[tokio::test]
async fn a_described_search_returns_a_ranking() {
    let parser = FakeQueryParser {
        intent: Intent {
            terms: "editorial".into(),
            parsed: true,
            ..Intent::default()
        },
    };
    let action = SearchTalentsAction::new(
        FakeTalentRepository::with(roster()),
        FakeEmbedder,
        FakePhotoEmbedder::default(),
        parser,
    );

    let outcome = action
        .execute(command("editorial look"))
        .await
        .expect("search runs");

    assert_eq!(outcome.total, 5);
    assert_eq!(outcome.talents.len(), 5);
    assert_eq!(
        outcome.talents[0].match_percent, 100,
        "the best match leads"
    );
}

#[tokio::test]
async fn hard_constraints_from_the_parser_reach_the_outcome() {
    let parser = FakeQueryParser {
        intent: Intent {
            terms: "editorial".into(),
            gender: Some("female".into()),
            age_min: Some(25),
            parsed: true,
            ..Intent::default()
        },
    };
    let action = SearchTalentsAction::new(
        FakeTalentRepository::with(roster()),
        FakeEmbedder,
        FakePhotoEmbedder::default(),
        parser,
    );

    let outcome = action
        .execute(command("woman over 25"))
        .await
        .expect("search runs");

    assert_eq!(outcome.intent.gender.as_deref(), Some("female"));
    assert!(outcome.intent.has_hard_constraints());
}

#[tokio::test]
async fn a_filters_only_search_needs_no_embedding() {
    let action = SearchTalentsAction::new(
        FakeTalentRepository::with(roster()),
        FakeEmbedder,
        FakePhotoEmbedder::default(),
        FakeQueryParser::default(),
    );

    let outcome = action.execute(command("")).await.expect("search runs");

    assert_eq!(outcome.talents.len(), 5);
    assert!(outcome.intent.terms.is_empty());
}

#[tokio::test]
async fn photos_join_the_ranking_when_they_are_weighted() {
    let action = SearchTalentsAction::new(
        FakeTalentRepository::with(pictured_roster()),
        FakeEmbedder,
        FakePhotoEmbedder::default(),
        described("surfer look"),
    );

    let outcome = action
        .execute(command("someone who looks like a surfer"))
        .await
        .expect("search runs");

    assert!(outcome.talents.iter().any(|t| t.photo_part > 0.0));
}

#[tokio::test]
async fn a_failing_photo_embedder_degrades_to_text_only() {
    let action = SearchTalentsAction::new(
        FakeTalentRepository::with(pictured_roster()),
        FakeEmbedder,
        FakePhotoEmbedder { fails: true },
        described("surfer look"),
    );

    let outcome = action
        .execute(command("someone who looks like a surfer"))
        .await
        .expect("the search still answers");

    assert_eq!(outcome.talents.len(), 5);
    assert!(outcome.talents.iter().all(|t| t.photo_part == 0.0));
}

#[tokio::test]
async fn a_zero_photo_weight_never_asks_for_a_photo_embedding() {
    let action = SearchTalentsAction::new(
        FakeTalentRepository::with(pictured_roster()),
        FakeEmbedder,
        FakePhotoEmbedder { fails: true },
        described("surfer look"),
    );

    let mut text_only = command("someone who looks like a surfer");
    text_only.weights.photo = 0.0;

    let outcome = action.execute(text_only).await.expect("search runs");

    assert!(outcome.talents.iter().all(|t| t.photo_part == 0.0));
}

#[tokio::test]
async fn a_soft_preference_from_the_parser_reorders_the_results() {
    let mut talents = roster();
    talents[4].hair_color = Some("none".into());

    let action = SearchTalentsAction::new(
        FakeTalentRepository::with(talents),
        FakeEmbedder,
        FakePhotoEmbedder::default(),
        FakeQueryParser {
            intent: Intent {
                terms: "bald man".into(),
                meaning: "bald, shaved head".into(),
                prefer: Preferences {
                    hair_color: Some("none".into()),
                    eye_color: None,
                },
                parsed: true,
                ..Intent::default()
            },
        },
    );

    let outcome = action.execute(command("some guy with no hair")).await.expect("search runs");

    assert_eq!(outcome.talents[0].talent.id, 5, "the fake ranks talent 5 last on text");
    assert_eq!(outcome.talents.len(), 5, "nobody is excluded for their hair");
}

#[tokio::test]
async fn an_appearance_request_weighs_photos_more() {
    let search = |look| {
        SearchTalentsAction::new(
            FakeTalentRepository::with(pictured_roster()),
            FakeEmbedder,
            FakePhotoEmbedder::default(),
            FakeQueryParser {
                intent: Intent {
                    terms: "surfer look".into(),
                    look,
                    parsed: true,
                    ..Intent::default()
                },
            },
        )
    };

    let normal = search(Look::Normal).execute(command("surfer")).await.unwrap();
    let high = search(Look::High).execute(command("surfer")).await.unwrap();

    let top_photo = |outcome: &app::discovery::use_cases::SearchOutcome| {
        outcome.talents.iter().map(|t| t.photo_part).fold(0.0, f64::max)
    };

    assert_eq!(top_photo(&high), 2.0 * top_photo(&normal));
}

mod traits {
    use std::collections::HashMap;

    use app::discovery::entities::{
        Facets, HeldTrait, Intent, OnboardingSections, RegistryEntry, RegistryMatch,
        ResolvedRequirement, Strength, Trait, TraitRequirement, TraitVocabulary,
    };
    use app::discovery::testing::{
        FakeEmbedder, FakePhotoEmbedder, FakePhotoReader, FakeQueryParser, FakeTalentRepository,
    };
    use app::discovery::use_cases::contracts::TraitRepository;
    use app::discovery::use_cases::SearchTalentsAction;

    use super::{command, roster};

    /// Talent 5 holds trait 1 ("face.nose: small"). `others` hold a different value in the same
    /// facet; the rest have nothing on record.
    struct OneHolder {
        others: Vec<i64>,
    }

    impl OneHolder {
        fn new(others: &[i64]) -> Self {
            Self { others: others.to_vec() }
        }
    }

    impl TraitRepository for OneHolder {
        async fn vocabulary(&self, _n: usize) -> laravel::Result<TraitVocabulary> {
            Ok(TraitVocabulary::default())
        }

        async fn resolve(
            &self,
            requirements: &[TraitRequirement],
        ) -> laravel::Result<Vec<ResolvedRequirement>> {
            Ok(requirements
                .iter()
                .map(|r| ResolvedRequirement {
                    requirement: r.clone(),
                    // "unheard" is a look nobody has ever been read with.
                    matches: if r.value == "unheard" { vec![] } else { vec![RegistryMatch {
                        trait_id: 1,
                        facet: r.facet.clone(),
                        value: r.value.clone(),
                        similarity: 1.0,
                    }] },
                })
                .collect())
        }

        async fn holding_any(&self, ids: &[i64], _min: f64) -> laravel::Result<Vec<i64>> {
            Ok(if ids.contains(&1) { vec![5] } else { vec![] })
        }

        async fn holding_facets(&self, _f: &[String], _e: &[i64], _m: f64) -> laravel::Result<Vec<i64>> {
            Ok(self.others.clone())
        }

        async fn photo_read(&self) -> laravel::Result<Vec<i64>> {
            Ok(vec![1, 2, 3, 4, 5])
        }

        async fn holders(&self, _ids: &[i64], _f: &Facets, _l: u64) -> laravel::Result<Vec<i64>> {
            Ok(vec![5])
        }

        async fn held_by(
            &self,
            _talents: &[i64],
            _traits: &[i64],
        ) -> laravel::Result<HashMap<i64, Vec<HeldTrait>>> {
            Ok(HashMap::from([(
                5,
                vec![HeldTrait {
                    trait_id: 1,
                    confidence: 0.9,
                    self_reported: false,
                    section: "photos".into(),
                    evidence: None,
                }],
            )]))
        }

        async fn sources(
            &self,
            _ids: &[i64],
            _fresh: bool,
            _limit: u64,
        ) -> laravel::Result<Vec<(i64, OnboardingSections)>> {
            Ok(vec![])
        }

        async fn replace_traits(&self, _id: i64, _t: Vec<Trait>, _v: &str) -> laravel::Result<usize> {
            Ok(0)
        }

        async fn entries(&self, _min: usize) -> laravel::Result<Vec<RegistryEntry>> {
            Ok(vec![])
        }

        async fn merge(&self, _into: i64, _members: &[i64]) -> laravel::Result<()> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn a_talent_holding_the_requested_trait_ranks_first() {
        let parser = FakeQueryParser {
            intent: Intent {
                terms: "small nose".into(),
                parsed: true,
                traits: vec![TraitRequirement {
                    facet: "face.nose".into(),
                    value: "small".into(),
                    strength: Strength::Prefer,
                    group: None,
                }],
                ..Intent::default()
            },
        };

        let outcome = SearchTalentsAction::new(
            FakeTalentRepository::with(roster()),
            FakeEmbedder,
            FakePhotoEmbedder::default(),
            parser,
        )
        .with_traits(OneHolder::new(&[1, 2]))
        .execute(command("small nose"))
        .await
        .unwrap();

        assert_eq!(outcome.talents[0].talent.id, 5, "last on text, first on traits");
        assert_eq!(outcome.talents[0].matched_traits.len(), 1);
        assert_eq!(outcome.requirements.len(), 1);
    }

    async fn search_requiring(value: &str, strength: Strength) -> app::discovery::use_cases::SearchOutcome {
        search_requiring_with(value, strength, &[1, 2]).await
    }

    async fn search_requiring_with(
        value: &str,
        strength: Strength,
        others: &[i64],
    ) -> app::discovery::use_cases::SearchOutcome {
        let parser = FakeQueryParser {
            intent: Intent {
                terms: "small nose".into(),
                parsed: true,
                traits: vec![TraitRequirement {
                    facet: "face.nose".into(),
                    value: value.into(),
                    strength,
                    group: None,
                }],
                ..Intent::default()
            },
        };

        SearchTalentsAction::new(
            FakeTalentRepository::with(roster()),
            FakeEmbedder,
            FakePhotoEmbedder::default(),
            parser,
        )
        .with_traits(OneHolder::new(others))
        .execute(command("small nose"))
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn a_named_look_leaves_out_only_those_on_record_without_it() {
        let outcome = search_requiring("small", Strength::Must).await;

        let ids: Vec<i64> = outcome.talents.iter().map(|t| t.talent.id).collect();
        assert_eq!(ids[0], 5, "the holder first");
        assert!(!ids.contains(&1) && !ids.contains(&2), "on record with another nose: out");
        assert!(ids.contains(&3) && ids.contains(&4), "nothing on record: shown");

        let unrecorded = outcome.talents.iter().find(|t| t.talent.id == 3).unwrap();
        assert_eq!(unrecorded.unconfirmed_traits, ["face nose: small"]);
        assert!(outcome.talents[0].unconfirmed_traits.is_empty());
    }

    #[tokio::test]
    async fn a_look_nobody_has_on_record_shows_everyone_unknown_to_confirm() {
        let outcome = search_requiring_with("unheard", Strength::Must, &[]).await;

        assert_eq!(outcome.talents.len(), 5, "missing data is never a no");
        assert!(outcome.talents.iter().all(|t| t.unconfirmed_traits == ["face nose: unheard"]));
        assert_eq!(outcome.unknown_looks, ["face nose: unheard"]);
    }

    #[tokio::test]
    async fn a_ruled_out_look_removes_whoever_has_it() {
        let outcome = search_requiring("small", Strength::Avoid).await;

        assert!(!outcome.talents.is_empty());
        assert!(outcome.talents.iter().all(|t| t.talent.id != 5));
        assert!(outcome.talents.iter().all(|t| (0..=100).contains(&t.match_percent)));
    }

    #[tokio::test]
    async fn a_ruled_out_look_another_source_denies_is_shown_flagged() {
        // Talent 5 has it by one source and holds another value by another ("tattoos: no",
        // stated, beside "tattoos: yes", seen).
        let outcome = search_requiring_with("small", Strength::Avoid, &[5]).await;

        let flagged = outcome.talents.iter().find(|t| t.talent.id == 5).expect("kept for the caster");
        assert_eq!(flagged.conflicting_traits, ["face nose: small"]);
    }

    fn nose(confidence: f64) -> Trait {
        Trait {
            confidence,
            ..Trait::new("face.nose.size", "small", app::discovery::entities::TraitKind::Appearance, app::discovery::entities::Section::Photos)
        }
    }

    fn by_photo(phrase: &str) -> app::discovery::use_cases::SearchTalentsCommand {
        app::discovery::use_cases::SearchTalentsCommand {
            photo: Some("data:image/jpeg;base64,AAAA".into()),
            ..command(phrase)
        }
    }

    #[tokio::test]
    async fn a_reference_photo_ranks_its_look_first_and_leaves_no_one_out() {
        let outcome = SearchTalentsAction::new(
            FakeTalentRepository::with(roster()),
            FakeEmbedder,
            FakePhotoEmbedder::default(),
            FakeQueryParser::default(),
        )
        .with_traits(OneHolder::new(&[1, 2]))
        .with_photo_reader(FakePhotoReader { traits: vec![nose(0.9), nose(0.2)], fails: false })
        .execute(by_photo(""))
        .await
        .unwrap();

        assert_eq!(outcome.talents[0].talent.id, 5, "the one with the pictured nose");
        assert_eq!(outcome.talents.len(), roster().len(), "a photo ranks, it never filters");
        assert_eq!(outcome.pictured, ["face nose size: small"], "unsure readings are not shown");
        assert_eq!(outcome.requirements[0].requirement.strength, Strength::Prefer);
    }

    #[tokio::test]
    async fn a_photo_that_cannot_be_read_at_all_fails_the_search() {
        let outcome = SearchTalentsAction::new(
            FakeTalentRepository::with(roster()),
            FakeEmbedder,
            FakePhotoEmbedder { fails: true },
            FakeQueryParser::default(),
        )
        .with_traits(OneHolder::new(&[1, 2]))
        .with_photo_reader(FakePhotoReader { traits: vec![], fails: true })
        .execute(by_photo(""))
        .await;

        assert!(outcome.is_err(), "never silently ignore the photo");
    }

    #[tokio::test]
    async fn a_photo_still_searches_by_look_when_it_cannot_be_read_into_traits() {
        let outcome = SearchTalentsAction::new(
            FakeTalentRepository::with(roster()),
            FakeEmbedder,
            FakePhotoEmbedder::default(),
            FakeQueryParser::default(),
        )
        .with_traits(OneHolder::new(&[1, 2]))
        .with_photo_reader(FakePhotoReader { traits: vec![], fails: true })
        .execute(by_photo(""))
        .await
        .unwrap();

        assert!(!outcome.talents.is_empty());
        assert!(outcome.pictured.is_empty());
    }
}
