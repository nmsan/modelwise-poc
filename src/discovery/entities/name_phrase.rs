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
const ONE_WORD_NEEDS_A_WHOLE_NAME_ABOVE: f64 = 0.9;
const WHOLE_NAME_WORD: f64 = 0.95;
const TRIGRAMS_ARE_RELIABLE_FROM: usize = 5;

pub fn is_a_name(phrase: &str, best_score: f64) -> bool {
    if !reads_like_name(phrase) {
        return false;
    }

    let floor = if phrase.split_whitespace().count() > 1 {
        MISSPELLED_NAME_STILL_MATCHES_ABOVE
    } else {
        ONE_WORD_NEEDS_A_WHOLE_NAME_ABOVE
    };

    best_score >= floor
}

pub fn is_worth_showing(phrase: &str, score: f64) -> bool {
    if score >= WHOLE_NAME_WORD {
        return true;
    }

    let letters = phrase.chars().filter(|c| c.is_alphabetic()).count();

    score >= MISSPELLED_NAME_STILL_MATCHES_ABOVE && letters >= TRIGRAMS_ARE_RELIABLE_FROM
}
