use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Ai {
    #[env("VOYAGE_API_KEY", required)]
    pub voyage_key: String,

    #[env("VOYAGE_MODEL", default = "voyage-3.5")]
    pub voyage_model: String,

    #[env("INTENT_PROVIDER", default = "openai")]
    pub intent_provider: String,

    #[env("ANTHROPIC_API_KEY")]
    pub anthropic_key: Option<String>,

    #[env("ANTHROPIC_MODEL", default = "claude-sonnet-5")]
    pub anthropic_model: String,

    #[env("OPENAI_API_KEY")]
    pub openai_key: Option<String>,

    #[env("OPENAI_MODEL", default = "gpt-5.1")]
    pub openai_model: String,
}
