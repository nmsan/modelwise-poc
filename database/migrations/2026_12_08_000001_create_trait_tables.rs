use laravel::db::AnyTransaction;

/// The open trait model: what AI analysis reads from each talent's onboarding sections and photos.
///
/// - `talent_sources` holds the raw onboarding sections, one JSON document per talent, as the
///   analyzers read them.
/// - `trait_facets` and `trait_registry` are the shared vocabulary. Analyzers may name any facet
///   or value, and are shown the registry so they reuse it. `traits:consolidate` later merges
///   values that mean the same into one entry, keeping the others as `aliases`, so talents and
///   search requests are described in the same terms.
/// - `talent_traits` links a talent to registry values, with a confidence, the section the trait
///   came from, the text or photo that justifies it, and whether the talent stated it themselves.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE talent_sources (
            talent_id bigint PRIMARY KEY REFERENCES talents(id) ON DELETE CASCADE,
            sections jsonb NOT NULL,
            analyzed_at timestamptz,
            analysis_version text
        )",
        "CREATE TABLE trait_facets (
            facet text PRIMARY KEY,
            kind text NOT NULL
        )",
        "CREATE TABLE trait_registry (
            id bigserial PRIMARY KEY,
            facet text NOT NULL REFERENCES trait_facets(facet) ON DELETE CASCADE,
            value text NOT NULL,
            aliases jsonb NOT NULL DEFAULT '[]',
            created_at timestamptz NOT NULL DEFAULT now(),
            UNIQUE (facet, value)
        )",
        "CREATE TABLE talent_traits (
            talent_id bigint NOT NULL REFERENCES talents(id) ON DELETE CASCADE,
            trait_id bigint NOT NULL REFERENCES trait_registry(id) ON DELETE CASCADE,
            source text NOT NULL,
            confidence real NOT NULL,
            evidence text,
            self_reported boolean NOT NULL DEFAULT false,
            analysis_version text NOT NULL,
            PRIMARY KEY (talent_id, trait_id, source)
        )",
        "CREATE INDEX talent_traits_trait_id_index ON talent_traits (trait_id)",
    ] {
        tx.query(sql).statement().await?;
    }

    Ok(())
}
