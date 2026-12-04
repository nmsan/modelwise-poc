import { NameMatch, ScoredTalent, Talent } from '@/modules/discovery/entities/Talent';
import { SearchQuery } from '@/modules/discovery/entities/SearchQuery';
import { SearchResults } from '@/modules/discovery/entities/SearchResults';

export const NOTHING_SEARCHED: SearchQuery = {
    q: '',
    genders: [],
    ages: [],
    country: '',
    hair: '',
    scope: 'all',
};

export function aTalent(attributes: Partial<Talent> = {}): Talent {
    return {
        id: 1,
        name: 'Joelle Glas',
        gender: 'female',
        age: 31,
        height: 175,
        country: 'Netherlands',
        city: 'Amsterdam',
        hair_color: 'brown',
        eye_color: 'blue',
        tag_text: 'Catwalk, Editorial',
        profile: 'A catwalk model from Amsterdam.',
        profile_picture: null,
        ...attributes,
    };
}

export function aRankedTalent(attributes: Partial<ScoredTalent> = {}): ScoredTalent {
    return {
        ...aTalent(),
        match_percent: 100,
        text_part: 0.4,
        semantic_part: 0.9,
        completeness_part: 0.3,
        ranked: true,
        ...attributes,
    };
}

export function aNameMatch(attributes: Partial<NameMatch> = {}): NameMatch {
    return { ...aTalent(), kind: 'exact', ...attributes };
}

export function someResults(attributes: Partial<SearchResults> = {}): SearchResults {
    return {
        intent: {
            terms: 'edgy, swimwear',
            gender: null,
            height_min: 175,
            height_max: null,
            age_min: 16,
            age_max: null,
            country: null,
            hair_color: null,
            eye_color: null,
            ethnicity: null,
            tattoos: null,
            unmapped: [],
            parsed: true,
            adults_by_default: true,
        },
        applied: [{ label: 'height from 175cm', source: 'phrase' }],
        total: 2817,
        eligible: 503,
        count: 1,
        talents: [aRankedTalent()],
        suggestions: [],
        name_matches: [],
        name_query: false,
        unknown_name: false,
        filters_bypassed: false,
        ...attributes,
    };
}
