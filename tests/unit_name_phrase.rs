use app::modules::discovery::entities::{is_a_name, is_worth_showing, reads_like_name};

#[test]
fn plain_names_read_as_names() {
    for phrase in ["Karim Azzoug", "Karim", "Azzoug", "Eric Ngirabatware"] {
        assert!(reads_like_name(phrase), "{phrase} should read as a name");
    }
}

#[test]
fn punctuation_in_a_name_is_stripped_not_whitelisted() {
    for phrase in [
        "Maleah O\u{2019}Niel",
        "Maleah O'Niel",
        "Jean-Luc Picard",
        "Daniel T.",
    ] {
        assert!(reads_like_name(phrase), "{phrase} should read as a name");
    }
}

#[test]
fn accented_names_read_as_names() {
    for phrase in ["Ana\u{ef}s Wembe", "Ren\u{e9}e"] {
        assert!(reads_like_name(phrase), "{phrase} should read as a name");
    }
}

#[test]
fn descriptions_do_not_read_as_names() {
    for phrase in [
        "edgy brunette for swimwear",
        "tall male catwalk model",
        "warm commercial look",
        "woman in her twenties",
    ] {
        assert!(
            !reads_like_name(phrase),
            "{phrase} should not read as a name"
        );
    }
}

#[test]
fn digits_and_measurements_are_never_a_name() {
    for phrase in ["175cm", "Karim 175", "30 years"] {
        assert!(
            !reads_like_name(phrase),
            "{phrase} should not read as a name"
        );
    }
}

#[test]
fn the_name_path_needs_a_phrase_and_a_match() {
    assert!(
        is_a_name("Karim Azzoug", 1.0),
        "an exact hit on a name takes the name path"
    );
    assert!(
        is_a_name("Karim Azoug", 0.6),
        "a misspelled surname still takes it"
    );
    assert!(!is_a_name("Karim Azzoug", 0.2), "a weak hit does not");
}

#[test]
fn a_short_description_is_held_back_by_its_score_not_by_the_word_list() {
    assert!(reads_like_name("edgy brunette"));

    assert!(!is_a_name("edgy brunette", 0.2));
    assert!(
        is_a_name("edgy brunette", 0.9),
        "if a talent really were named this, it would match"
    );
}

#[test]
fn a_short_needle_never_shows_a_fuzzy_match() {
    assert!(
        !is_worth_showing("red", 0.6),
        "three letters trigram-match half the roster"
    );
    assert!(!is_worth_showing("tan", 0.7));
    assert!(
        is_worth_showing("red", 0.95),
        "a whole name word still shows"
    );
}

#[test]
fn a_long_needle_still_tolerates_a_typo() {
    assert!(is_worth_showing("Ngirabatwarre", 0.6));
    assert!(is_worth_showing("Karim Azoug", 0.6));
}

#[test]
fn one_word_takes_the_exclusive_path_only_on_a_whole_name() {
    assert!(is_a_name("Karim", 0.95), "a whole first name");
    assert!(!is_a_name("red", 0.6), "a fragment of someone else's name");
}
