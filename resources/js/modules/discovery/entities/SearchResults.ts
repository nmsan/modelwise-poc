import { NameMatch, ScoredTalent } from '@/modules/discovery/entities/Talent';

export type Intent = {
    terms: string;
    gender: string | null;
    height_min: number | null;
    height_max: number | null;
    age_min: number | null;
    age_max: number | null;
    country: string | null;
    hair_color: string | null;
    eye_color: string | null;
    ethnicity: string | null;
    tattoos: boolean | null;
    unmapped: string[];
    parsed: boolean;
    adults_by_default: boolean;
};

export type Constraint = { label: string; source: string };

export type Suggestion = { label: string; apply: Record<string, string> };

export type SearchResults = {
    intent: Intent;
    applied: Constraint[];
    total: number;
    eligible: number;
    count: number;
    talents: ScoredTalent[];
    suggestions: Suggestion[];
    name_matches: NameMatch[];
    name_query: boolean;
    unknown_name: boolean;
    filters_bypassed: boolean;
};

export type Explanation = {
    excluding: string;
    ranking: string;
    eligible: number;
    count: number;
    total: number;
};

export function explain(results: SearchResults): Explanation {
    return {
        excluding: results.applied.map((constraint) => constraint.label).join(', ') || 'none',
        ranking: results.intent.terms || '—',
        eligible: results.eligible,
        count: results.count,
        total: results.total,
    };
}

export function excludesNobody(results: SearchResults): boolean {
    return results.applied.length === 0;
}
