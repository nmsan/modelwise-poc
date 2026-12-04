import { useCallback, useState } from 'react';

import { SearchQuery, clearedFilters } from '@/modules/discovery/entities/SearchQuery';
import { Suggestion } from '@/modules/discovery/entities/SearchResults';
import { relaxedBy } from '@/modules/discovery/entities/relaxedBy';
import { TalentSearchContract } from '@/modules/discovery/use-cases/contracts/TalentSearchContract';

export function useTalentSearch(search: TalentSearchContract, submitted: SearchQuery) {
    const [query, setQuery] = useState(submitted);
    const [isSearching, setIsSearching] = useState(false);

    const submit = useCallback(
        (next: SearchQuery) => {
            setQuery(next);
            search.submit(next, {
                onStarted: () => setIsSearching(true),
                onSettled: () => setIsSearching(false),
            });
        },
        [search],
    );

    const describe = useCallback((phrase: string) => {
        setQuery((current) => ({ ...current, q: phrase }));
    }, []);

    const searchFor = useCallback(
        (phrase: string) => submit({ ...query, q: phrase }),
        [submit, query],
    );

    return {
        query,
        isSearching,
        describe,
        submit,
        searchFor,
        searchAsDescribed: useCallback(() => submit(query), [submit, query]),
        relaxWith: useCallback(
            (suggestion: Suggestion) => submit(relaxedBy(query, suggestion)),
            [submit, query],
        ),
        widen: useCallback(() => submit(clearedFilters(query)), [submit, query]),
        onlyWithPhotos: useCallback(() => submit({ ...query, scope: 'photos' }), [submit, query]),
    };
}
