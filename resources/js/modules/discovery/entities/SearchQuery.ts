export type Scope = 'all' | 'photos';

export type SearchQuery = {
    q: string;
    genders: string[];
    ages: string[];
    country: string;
    hair: string;
    scope: Scope;
};

export function activeFilterCount(query: SearchQuery): number {
    return (
        query.genders.length +
        query.ages.length +
        (query.country ? 1 : 0) +
        (query.hair ? 1 : 0) +
        (query.scope === 'photos' ? 1 : 0)
    );
}

export function clearedFilters(query: SearchQuery): SearchQuery {
    return { ...query, genders: [], ages: [], country: '', hair: '' };
}
