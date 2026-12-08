#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgeBand {
    pub from: i32,
    pub to: i32,
}

impl AgeBand {
    pub fn parse(label: &str) -> Option<Self> {
        match label.trim().split_once('-') {
            Some((from, to)) => Some(Self {
                from: from.trim().parse().ok()?,
                to: to.trim().parse().ok()?,
            }),
            None => label
                .trim()
                .trim_end_matches('+')
                .parse()
                .ok()
                .map(|from| Self { from, to: 120 }),
        }
    }

    pub fn label(&self) -> String {
        if self.to >= 120 {
            format!("{}+", self.from)
        } else {
            format!("{}-{}", self.from, self.to)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    Everyone,
    WithPhoto,
}

#[derive(Clone, Debug, Default)]
pub struct Facets {
    pub genders: Vec<String>,
    pub ages: Vec<AgeBand>,
    pub country: Option<String>,
    pub hair_color: Option<String>,
    pub scope: Scope,
    /// Only talents whose onboarding has been analyzed into traits. For comparing the trait
    /// search side by side while only part of the roster is analyzed.
    pub analyzed_only: bool,
    /// Set by the search, never by the caster: when the request names a look, only the talents
    /// who have it. `Some(empty)` means nobody does.
    pub only: Option<Vec<i64>>,
    /// Set by the search: talents who have a look the request rules out.
    pub except: Vec<i64>,
}

impl Facets {
    pub fn is_empty(&self) -> bool {
        self.genders.is_empty()
            && self.ages.is_empty()
            && self.country.is_none()
            && self.hair_color.is_none()
            && self.scope == Scope::Everyone
    }

    pub fn active_count(&self) -> usize {
        self.genders.len()
            + self.ages.len()
            + usize::from(self.country.is_some())
            + usize::from(self.hair_color.is_some())
            + usize::from(self.scope == Scope::WithPhoto)
    }
}
