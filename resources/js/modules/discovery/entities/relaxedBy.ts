import { bandsWithin } from '@/modules/discovery/entities/AgeBand';
import { SearchQuery } from '@/modules/discovery/entities/SearchQuery';
import { Suggestion } from '@/modules/discovery/entities/SearchResults';

export function relaxedBy(query: SearchQuery, suggestion: Suggestion): SearchQuery {
    const { apply } = suggestion;

    return {
        ...query,
        q: 'q' in apply ? apply.q : query.q,
        genders: 'gender' in apply ? [] : query.genders,
        ages: 'age' in apply ? bandsWithin(apply.age) : query.ages,
        country: 'country' in apply ? apply.country : query.country,
        hair: 'hair' in apply ? apply.hair : query.hair,
    };
}
