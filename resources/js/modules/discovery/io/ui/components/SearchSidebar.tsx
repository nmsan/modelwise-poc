import { useState } from 'react';

import { AGE_BANDS } from '@/modules/discovery/entities/AgeBand';
import { FilterOptions } from '@/modules/discovery/entities/FilterOptions';
import { SearchQuery, activeFilterCount } from '@/modules/discovery/entities/SearchQuery';
import { toggledValue } from '@/modules/discovery/entities/toggledValue';
import { FiltersIcon, SearchIcon, UploadIcon } from '@/modules/discovery/io/ui/components/Icons';

type Props = {
    query: SearchQuery;
    filters: FilterOptions;
    onDescribe: (phrase: string) => void;
    onRefine: (query: SearchQuery) => void;
    onSearch: () => void;
};

export default function SearchSidebar({ query, filters, onDescribe, onRefine, onSearch }: Props) {
    const [photoMode, setPhotoMode] = useState(false);
    const [filtersOpen, setFiltersOpen] = useState(true);

    return (
        <aside className="search" aria-label="Search">
            <div className="aside-title">Search</div>
            <div className="seg" role="group" aria-label="Search mode">
                <button aria-pressed={!photoMode} onClick={() => setPhotoMode(false)}>
                    Describe
                </button>
                <button aria-pressed={photoMode} onClick={() => setPhotoMode(true)}>
                    Photo
                </button>
            </div>

            <label className="field" hidden={photoMode}>
                <span className="field-label">
                    Describe the look <span className="ai-badge">AI</span>
                </span>
                <textarea
                    rows={4}
                    value={query.q}
                    placeholder="Man around 30 from Belgium, some acting experience — or a talent's name"
                    onChange={(event) => onDescribe(event.target.value)}
                    onKeyDown={(event) => {
                        if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
                            onSearch();
                        }
                    }}
                />
            </label>

            <div className="dropzone" hidden={!photoMode}>
                <UploadIcon />
                Drop a reference photo, or choose a file
                <span className="dropzone-note">
                    Not wired in this prototype — the describe mode runs the real search.
                </span>
            </div>

            <button className="search-btn" onClick={onSearch}>
                <SearchIcon />
                Search
            </button>

            <div className="rule" />

            <button
                className="filters-toggle"
                aria-expanded={filtersOpen}
                onClick={() => setFiltersOpen((open) => !open)}
            >
                <FiltersIcon />
                Filters <span className="count-pill">{activeFilterCount(query)}</span>
                <span className="filters-hint">These exclude</span>
            </button>

            <div className="filters" hidden={!filtersOpen}>
                <div className="group">
                    <div className="group-label">Show</div>
                    <div className="seg vertical" role="group" aria-label="Show">
                        <button
                            aria-pressed={query.scope === 'all'}
                            onClick={() => onRefine({ ...query, scope: 'all' })}
                        >
                            All talents
                        </button>
                        <button
                            aria-pressed={query.scope === 'photos'}
                            onClick={() => onRefine({ ...query, scope: 'photos' })}
                        >
                            With a photo
                        </button>
                    </div>
                </div>

                <div className="group">
                    <div className="group-label">Gender</div>
                    {['male', 'female'].map((gender) => (
                        <label className="check" key={gender}>
                            <input
                                type="checkbox"
                                checked={query.genders.includes(gender)}
                                onChange={() =>
                                    onRefine({
                                        ...query,
                                        genders: toggledValue(query.genders, gender),
                                    })
                                }
                            />
                            {gender === 'male' ? 'Male' : 'Female'}
                        </label>
                    ))}
                </div>

                <div className="group">
                    <div className="group-label">Age range</div>
                    <div className="chips">
                        {AGE_BANDS.map((band) => (
                            <button
                                key={band}
                                className="chip"
                                aria-pressed={query.ages.includes(band)}
                                onClick={() =>
                                    onRefine({ ...query, ages: toggledValue(query.ages, band) })
                                }
                            >
                                {band}
                            </button>
                        ))}
                    </div>
                </div>

                <label className="group">
                    <span className="group-label">Country</span>
                    <select
                        value={query.country}
                        onChange={(event) => onRefine({ ...query, country: event.target.value })}
                    >
                        <option value="">All countries</option>
                        {filters.countries.map((country) => (
                            <option key={country.value} value={country.value}>
                                {country.value} ({country.count})
                            </option>
                        ))}
                    </select>
                </label>

                <label className="group">
                    <span className="group-label">Hair colour</span>
                    <select
                        value={query.hair}
                        onChange={(event) => onRefine({ ...query, hair: event.target.value })}
                    >
                        <option value="">All colours</option>
                        {filters.hair_colours.map((colour) => (
                            <option key={colour.value} value={colour.value}>
                                {colour.value} ({colour.count})
                            </option>
                        ))}
                    </select>
                </label>
            </div>
        </aside>
    );
}
