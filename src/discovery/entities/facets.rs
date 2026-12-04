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
