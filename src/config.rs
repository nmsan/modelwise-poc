use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Ai {
    #[env("VOYAGE_API_KEY", required)]
    pub voyage_key: String,

    #[env("VOYAGE_MODEL", default = "voyage-3.5")]
    pub voyage_model: String,

    /// Embeds photos and the text queries compared with them. Must stay the same model for both.
    #[env("VOYAGE_MULTIMODAL_MODEL", default = "voyage-multimodal-3.5")]
    pub voyage_multimodal_model: String,

    /// Where `profile_pictures/...` keys are served from.
    #[env("PHOTO_CDN_URL", default = "https://mdlws.twic.pics/")]
    pub photo_cdn_url: String,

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

    /// Who reads onboarding into traits: `openai` or `anthropic`. Defaults to INTENT_PROVIDER.
    #[env("TRAIT_PROVIDER")]
    pub trait_provider: Option<String>,

    /// Must read images.
    #[env("TRAIT_OPENAI_MODEL", default = "gpt-5.1")]
    pub trait_openai_model: String,

    #[env("TRAIT_ANTHROPIC_MODEL", default = "claude-opus-5-5")]
    pub trait_anthropic_model: String,
}
