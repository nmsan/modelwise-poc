mod facets;
mod intent;
mod name_match;
mod name_phrase;
mod scoring;
mod talent;

pub use facets::{AgeBand, Facets, Scope};
pub use intent::Intent;
pub use name_match::{NameKind, NameMatch};
pub use name_phrase::{is_a_name, reads_like_name};
pub use scoring::{Weights, fuse};
pub use talent::{Candidate, ScoredTalent, Talent};
