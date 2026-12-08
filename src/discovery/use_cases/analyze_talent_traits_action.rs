use crate::discovery::entities::{OnboardingSections, Section, Trait, TraitVocabulary};

use super::contracts::{TraitExtractor, TraitRepository};

/// Bump when an analyzer prompt or the section rules change, so stored traits can be told apart
/// and re-run.
pub const ANALYSIS_VERSION: &str = "traits-v7";

/// Photos per talent sent to the vision analyzer.
pub const PHOTOS_PER_TALENT: usize = 8;

/// What analyzing one talent produced, per section, for the command's report.
#[derive(Debug, Default)]
pub struct AnalysisReport {
    pub talent_id: i64,
    pub per_section: Vec<(Section, usize)>,
    pub failed: Vec<(Section, String)>,
    pub stored: usize,
}

/// Read one talent's onboarding into traits, section by section, and store them.
///
/// Structured answers are read directly. Characteristics, professional background and photos
/// each go to their own analyzer, so a failure in one costs only that section. A failed section
/// is reported and its traits are simply missing until the next run.
pub struct AnalyzeTalentTraitsAction<T, X>
where
    T: TraitRepository,
    X: TraitExtractor,
{
    traits: T,
    extractor: X,
}

impl<T, X> AnalyzeTalentTraitsAction<T, X>
where
    T: TraitRepository,
    X: TraitExtractor,
{
    pub fn new(traits: T, extractor: X) -> Self {
        Self { traits, extractor }
    }

    pub async fn execute(
        &self,
        talent_id: i64,
        sections: &OnboardingSections,
    ) -> laravel::Result<AnalysisReport> {
        // The registry as it stands, so analyzers reuse existing facets and values.
        let vocabulary = self.traits.vocabulary(20).await.unwrap_or_else(|error| {
            tracing::warn!(%error, "trait vocabulary unavailable; analyzing without it");
            TraitVocabulary::default()
        });

        let mut report = AnalysisReport {
            talent_id,
            ..AnalysisReport::default()
        };
        let mut traits: Vec<Trait> = Vec::new();

        for (section, read) in [
            (Section::Personal, sections.personal_traits()),
            (Section::Skills, sections.skill_traits()),
            (Section::Socials, sections.social_traits()),
            (Section::ExclusiveCountries, sections.exclusivity_traits()),
        ] {
            report.per_section.push((section, read.len()));
            traits.extend(read);
        }

        let photos = if sections.adult() {
            sections.photos.for_analysis(PHOTOS_PER_TALENT)
        } else {
            vec![]
        };

        let (characteristics, professional, pictured) = laravel::task::join!(
            async {
                if sections.has_characteristics() {
                    Some(
                        self.extractor
                            .characteristics(&sections.characteristics, &vocabulary)
                            .await,
                    )
                } else {
                    None
                }
            },
            async {
                if sections.has_professional_background() {
                    Some(self.extractor.professional(sections, &vocabulary).await)
                } else {
                    None
                }
            },
            async {
                if photos.is_empty() {
                    None
                } else {
                    Some(self.extractor.photos(&photos, &vocabulary).await)
                }
            },
        );

        for (section, outcome) in [
            (Section::Characteristics, characteristics),
            (Section::Professional, professional),
            (Section::Photos, pictured),
        ] {
            match outcome {
                None => report.per_section.push((section, 0)),
                Some(Ok(read)) => {
                    let read: Vec<Trait> = read
                        .into_iter()
                        .filter_map(|t| t.normalized(section))
                        .collect();

                    report.per_section.push((section, read.len()));
                    traits.extend(read);
                }
                Some(Err(error)) => report.failed.push((section, error.to_string())),
            }
        }

        // Nothing replaces a talent's traits when a whole analysis failed: keep what they had.
        if !report.failed.is_empty() && traits.is_empty() {
            return Ok(report);
        }

        report.stored = self
            .traits
            .replace_traits(talent_id, traits, ANALYSIS_VERSION)
            .await?;

        Ok(report)
    }
}
