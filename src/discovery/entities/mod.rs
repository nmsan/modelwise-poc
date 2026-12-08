mod brief;
mod facets;
mod intent;
mod name_match;
mod name_phrase;
mod onboarding;
mod scoring;
mod talent;
mod talent_profile;
mod traits;
mod vocabulary;

pub use brief::{BriefRole, MOST_ROLES};
pub use facets::{AgeBand, Facets, Scope};
pub use intent::{Intent, Look, Preferences};
pub use vocabulary::Vocabulary;
pub use name_match::{NameKind, NameMatch};
pub use name_phrase::{is_a_name, is_worth_showing, reads_like_name};
pub use onboarding::{LabelledPhoto, OnboardingSections, PHOTOS_FROM_AGE};
pub use scoring::{Weights, fuse, fuse_preferring, fuse_with_traits};
pub use talent::{Candidate, ScoredTalent, Talent};
pub use talent_profile::{TalentProfile, split_tags};
pub use traits::{
    Absence, BodyReading, FILTER_CONFIDENCE, FacetValues, HeldTrait, NoseReading, RegistryEntry, RegistryMatch,
    RequiredLook,
    ResolvedRequirement, Section, Strength, SynonymGroup, Trait, TraitFilter,
    TraitKind, TraitRequirement, TraitScore, TraitVocabulary, absence, allowed_from_photos, facet_key, label,
    score_traits,
    value_key,
};
