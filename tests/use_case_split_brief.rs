use app::discovery::entities::{BriefRole, MOST_ROLES};
use app::discovery::use_cases::SplitBriefAction;
use app::discovery::use_cases::contracts::BriefReader;

struct Reads(Vec<BriefRole>);

impl BriefReader for Reads {
    async fn read(&self, _brief: &str) -> laravel::Result<Vec<BriefRole>> {
        Ok(self.0.clone())
    }
}

fn role(title: &str, search: &str) -> BriefRole {
    BriefRole { title: title.into(), search: search.into(), ..BriefRole::default() }
}

#[tokio::test]
async fn an_empty_brief_is_never_sent_to_the_reader() {
    let roles = SplitBriefAction::new(Reads(vec![role("Mother", "woman 35-40")]))
        .execute("   ")
        .await
        .unwrap();

    assert!(roles.is_empty());
}

#[tokio::test]
async fn roles_without_a_search_are_dropped_and_untitled_ones_named() {
    let roles = SplitBriefAction::new(Reads(vec![
        role("Mood images", "  "),
        role("", " woman 35-40, based in the Benelux "),
    ]))
    .execute("A brief")
    .await
    .unwrap();

    assert_eq!(roles.len(), 1);
    assert_eq!(roles[0].search, "woman 35-40, based in the Benelux");
    assert_eq!(roles[0].title, "woman 35-40, based in the Benelux");
}

#[tokio::test]
async fn a_misread_brief_is_cut_to_the_most_roles() {
    let many = (0..25).map(|i| role(&format!("Role {i}"), "a man")).collect();
    let roles = SplitBriefAction::new(Reads(many)).execute("A brief").await.unwrap();

    assert_eq!(roles.len(), MOST_ROLES);
}

#[test]
fn a_loosely_written_reply_still_reads() {
    let reply = r#"{"title":"Runner","people":"3","search":"fit man","not_searched":"shoot 12 May"}"#;
    let role: BriefRole = serde_json::from_str(reply).unwrap();

    assert_eq!(role.people, Some(3));
    assert_eq!(role.not_searched, vec!["shoot 12 May".to_string()]);
}
