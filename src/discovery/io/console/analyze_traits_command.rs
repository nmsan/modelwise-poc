use futures_util::StreamExt;
use futures_util::stream;
use laravel::console::{Console, command};

use crate::discovery::io::ai::LanguageModelTraitExtractor;
use crate::discovery::io::database::PostgresTraitRepository;
use crate::discovery::use_cases::contracts::TraitRepository;
use crate::discovery::use_cases::{
    AnalysisReport, AnalyzeTalentTraitsAction, ConsolidateTraitRegistryAction,
};

/// Read talents' onboarding sections and photos into traits.
///
/// Load the sections first with `tools/import_sources.sh`. Talents already analyzed are skipped
/// unless `--fresh` is given.
#[command("traits:analyze")]
pub async fn analyze_traits(
    /// Analyze these talents only.
    #[arg(long = "id")]
    ids: Vec<i64>,
    /// Stop after this many talents.
    #[arg(long, default_value_t = 50)]
    limit: u64,
    /// Talents analyzed at the same time.
    #[arg(long, default_value_t = 4)]
    concurrency: usize,
    /// Re-analyze talents that already have traits.
    #[arg(long)]
    fresh: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let pending = PostgresTraitRepository.sources(&ids, fresh, limit).await?;
    let total = pending.len();

    console.line(format!("Analyzing {total} talents, {concurrency} at a time..."));

    let action = AnalyzeTalentTraitsAction::new(PostgresTraitRepository, LanguageModelTraitExtractor);

    let reports: Vec<laravel::Result<AnalysisReport>> = stream::iter(pending)
        .map(|(id, sections)| {
            let action = &action;
            async move { action.execute(id, &sections).await }
        })
        .buffer_unordered(concurrency.max(1))
        .collect()
        .await;

    let (mut analyzed, mut stored, mut failures) = (0usize, 0usize, 0usize);

    for report in reports {
        match report {
            Ok(report) => {
                analyzed += 1;
                stored += report.stored;

                let sections = report
                    .per_section
                    .iter()
                    .map(|(section, count)| format!("{} {count}", section.as_str()))
                    .collect::<Vec<_>>()
                    .join(", ");

                console.line(format!("  #{}: {} traits ({sections})", report.talent_id, report.stored));

                for (section, error) in &report.failed {
                    failures += 1;
                    console.line(format!("    {} failed: {error}", section.as_str()));
                }
            }
            Err(error) => {
                failures += 1;
                console.line(format!("  failed: {error}"));
            }
        }
    }

    console.line(format!(
        "Done: {analyzed} of {total} analyzed, {stored} traits stored, {failures} failures."
    ));

    Ok(())
}

/// Merge trait registry values that mean the same thing ("blond" into "blonde").
#[command("traits:consolidate")]
pub async fn consolidate_traits(console: &mut Console) -> laravel::Result<()> {
    let merges =
        ConsolidateTraitRegistryAction::new(PostgresTraitRepository, LanguageModelTraitExtractor)
            .execute()
            .await?;

    for merge in &merges {
        console.line(format!(
            "  {}: {} <- {}",
            merge.facet,
            merge.kept,
            merge.merged.join(", ")
        ));
    }

    console.line(format!("Done: {} merges.", merges.len()));

    Ok(())
}
