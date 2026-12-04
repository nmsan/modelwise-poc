import { SearchQuery } from '@/modules/discovery/entities/SearchQuery';

export function toSearchParams(query: SearchQuery): Record<string, string> {
    const params: Record<string, string> = { q: query.q };

    if (query.genders.length) {
        params.gender = query.genders.join(',');
    }

    if (query.ages.length) {
        params.age = query.ages.join(',');
    }

    if (query.country) {
        params.country = query.country;
    }

    if (query.hair) {
        params.hair = query.hair;
    }

    if (query.scope === 'photos') {
        params.scope = query.scope;
    }

    return params;
}
