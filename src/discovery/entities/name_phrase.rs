const ONLY_EVER_DESCRIBES_A_LOOK: [&str; 24] = [
    "look",
    "vibe",
    "model",
    "talent",
    "male",
    "female",
    "man",
    "woman",
    "girl",
    "boy",
    "with",
    "for",
    "from",
    "around",
    "tall",
    "short",
    "hair",
    "eyes",
    "campaign",
    "shoot",
    "editorial",
    "commercial",
    "years",
    "experience",
];

pub fn reads_like_name(phrase: &str) -> bool {
    let words: Vec<&str> = phrase.split_whitespace().collect();

    if words.is_empty() || words.len() > 3 {
        return false;
    }

    let mut letters = 0;
    let mut longest = 0;

    for word in &words {
        if word.chars().any(char::is_numeric) {
            return false;
        }

        let clean: String = word
            .chars()
            .filter(|c| c.is_alphabetic())
            .collect::<String>()
            .to_lowercase();

        if clean.is_empty() || ONLY_EVER_DESCRIBES_A_LOOK.contains(&clean.as_str()) {
            return false;
        }

        letters += clean.chars().count();
        longest = longest.max(clean.chars().count());
    }

    letters >= 3 && longest >= 2
}

const MISSPELLED_NAME_STILL_MATCHES_ABOVE: f64 = 0.5;

pub fn is_a_name(phrase: &str, best_score: f64) -> bool {
    best_score >= MISSPELLED_NAME_STILL_MATCHES_ABOVE && reads_like_name(phrase)
}
