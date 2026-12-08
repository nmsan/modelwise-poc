use app::discovery::entities::Talent;
use app::discovery::testing::FakeTalentRepository;
use app::discovery::use_cases::GetTalentProfileAction;

fn talent(id: i64) -> Talent {
    Talent {
        id,
        name: format!("Talent {id}"),
        gender: Some("female".into()),
        age: Some(27),
        height: Some(176.0),
        country: Some("Belgium".into()),
        city: Some("Antwerp".into()),
        hair_color: Some("brown".into()),
        eye_color: Some("green".into()),
        tag_text: "Catwalk, Fashion, , Yoga 🧘".into(),
        profile: "Female, 27 years old".into(),
        profile_picture: None,
    }
}

#[tokio::test]
async fn opens_the_profile_of_a_known_talent() {
    let action = GetTalentProfileAction::new(FakeTalentRepository::with(vec![talent(1), talent(2)]));

    let profile = action.execute(2).await.unwrap().expect("talent 2 exists");

    assert_eq!(profile.talent.id, 2);
    assert_eq!(profile.talent.city.as_deref(), Some("Antwerp"));
    assert_eq!(profile.tags, vec!["Catwalk", "Fashion", "Yoga 🧘"]);
}

#[tokio::test]
async fn an_unknown_talent_has_no_profile() {
    let action = GetTalentProfileAction::new(FakeTalentRepository::with(vec![talent(1)]));

    assert!(action.execute(99).await.unwrap().is_none());
}
