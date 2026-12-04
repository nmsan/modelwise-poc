use app::modules::discovery::entities::{Facets, Intent, Talent, Weights};
use app::modules::discovery::testing::{FakeEmbedder, FakeQueryParser, FakeTalentRepository};
use app::modules::discovery::use_cases::{SearchTalentsAction, SearchTalentsCommand};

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

fn command(phrase: &str) -> SearchTalentsCommand {
    SearchTalentsCommand {
        phrase: phrase.into(),
        facets: Facets::default(),
        weights: Weights::default(),
        limit: 24,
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
    let action =
        SearchTalentsAction::new(FakeTalentRepository::with(roster()), FakeEmbedder, parser);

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
    let action =
        SearchTalentsAction::new(FakeTalentRepository::with(roster()), FakeEmbedder, parser);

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
        FakeQueryParser::default(),
    );

    let outcome = action.execute(command("")).await.expect("search runs");

    assert_eq!(outcome.talents.len(), 5);
    assert!(outcome.intent.terms.is_empty());
}
