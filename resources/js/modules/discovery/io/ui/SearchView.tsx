import { Head } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import { FilterOptions } from '@/modules/discovery/entities/FilterOptions';
import { SearchQuery } from '@/modules/discovery/entities/SearchQuery';
import { SearchResults } from '@/modules/discovery/entities/SearchResults';
import { createActiveRoles } from '@/modules/discovery/io/data-access/createActiveRoles';
import { createShortlistStore } from '@/modules/discovery/io/data-access/createShortlistStore';
import { createTalentSearch } from '@/modules/discovery/io/data-access/createTalentSearch';
import AppHeader from '@/modules/discovery/io/ui/components/AppHeader';
import ResultsPane from '@/modules/discovery/io/ui/components/ResultsPane';
import RolesRail from '@/modules/discovery/io/ui/components/RolesRail';
import SearchSidebar from '@/modules/discovery/io/ui/components/SearchSidebar';
import WiseDock from '@/modules/discovery/io/ui/components/WiseDock';
import { useShortlist } from '@/modules/discovery/use-cases/useShortlist';
import { useTalentSearch } from '@/modules/discovery/use-cases/useTalentSearch';

type SearchViewProps = {
    query: SearchQuery;
    results: SearchResults | null;
    filters: FilterOptions;
};

export default function SearchView({ query, results, filters }: SearchViewProps) {
    const search = useTalentSearch(useMemo(() => createTalentSearch(), []), query);
    const shortlist = useShortlist(
        useMemo(() => createActiveRoles(), []),
        useMemo(() => createShortlistStore(), []),
    );
    const [wiseOpen, setWiseOpen] = useState(false);

    return (
        <>
            <Head title="Find talent" />

            <AppHeader wiseOpen={wiseOpen} onToggleWise={() => setWiseOpen((open) => !open)} />

            <div className="shell">
                <SearchSidebar
                    query={search.query}
                    filters={filters}
                    onDescribe={search.describe}
                    onRefine={search.submit}
                    onSearch={search.searchAsDescribed}
                />

                <div className="results">
                    <main className="pane">
                        <div className="head-row">
                            <div>
                                <h1>
                                    <span className="lead">Find your</span>{' '}
                                    <span className="b">talent</span>
                                    <span className="dot">.</span>
                                </h1>
                                <p className="sub">
                                    Book real people for a shoot, or license their digital twin.
                                </p>
                            </div>
                            <a href="#" className="creator-link">
                                Looking for creators? Go to creator search
                            </a>
                        </div>

                        <ResultsPane
                            results={results}
                            phrase={query.q}
                            isSearching={search.isSearching}
                            isShortlisted={shortlist.isShortlisted}
                            onShortlist={shortlist.toggleShortlisted}
                            onExample={search.searchFor}
                            onSuggestion={search.relaxWith}
                        />
                    </main>

                    <WiseDock
                        results={results}
                        open={wiseOpen}
                        onOpen={() => setWiseOpen(true)}
                        onClose={() => setWiseOpen(false)}
                        onWiden={search.widen}
                        onPhotosOnly={search.onlyWithPhotos}
                        onAsk={search.searchFor}
                    />
                </div>

                <RolesRail
                    roles={shortlist.roles}
                    shortlists={shortlist.shortlists}
                    activeRole={shortlist.activeRole}
                    onSelectRole={shortlist.selectRole}
                />
            </div>
        </>
    );
}
