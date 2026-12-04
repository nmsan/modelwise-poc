import { NameMatch, ScoredTalent, castingTag, heightLabel } from '@/modules/discovery/entities/Talent';
import { SearchResults, Suggestion, excludesNobody } from '@/modules/discovery/entities/SearchResults';
import TalentCard from '@/modules/discovery/io/ui/components/TalentCard';
import { EXAMPLE_BRIEFS } from '@/modules/discovery/io/ui/exampleBriefs';
import { matchBreakdown } from '@/modules/discovery/io/ui/view-models/matchBreakdown';
import { nameKindLabel } from '@/modules/discovery/io/ui/view-models/nameKindLabel';

type Props = {
    results: SearchResults | null;
    phrase: string;
    isSearching: boolean;
    isShortlisted: (talent: number) => boolean;
    onShortlist: (talent: number) => void;
    onExample: (brief: string) => void;
    onSuggestion: (suggestion: Suggestion) => void;
};

export default function ResultsPane({
    results,
    phrase,
    isSearching,
    isShortlisted,
    onShortlist,
    onExample,
    onSuggestion,
}: Props) {
    const shortlisting = (talent: number) => ({
        shortlisted: isShortlisted(talent),
        onShortlist: () => onShortlist(talent),
    });

    if (isSearching) {
        return (
            <div className="state">
                <h2>Searching…</h2>
                <p>Reading the description, then ranking the roster.</p>
            </div>
        );
    }

    if (!results) {
        return (
            <div className="state">
                <h2>Describe who you are looking for</h2>
                <p>
                    Facts you state — gender, age, height, country — filter the roster. Everything
                    else, like a vibe or a campaign type, ranks it.
                </p>
                <div className="group-label">Try one of these</div>
                <div className="suggest">
                    {EXAMPLE_BRIEFS.map((brief) => (
                        <button key={brief} onClick={() => onExample(brief)}>
                            {brief}
                        </button>
                    ))}
                </div>
            </div>
        );
    }

    const named = results.name_matches.length ? (
        <div className="named">
            <div className="named-head">
                <h2>
                    {results.name_matches.length} talent
                    {results.name_matches.length === 1 ? '' : 's'} named “{phrase}”
                </h2>
                {results.filters_bypassed ? (
                    <span className="named-note warn">Shown regardless of your filters</span>
                ) : null}
            </div>
            <div className="grid">
                {results.name_matches.map((match) => (
                    <NameCard key={match.id} match={match} {...shortlisting(match.id)} />
                ))}
            </div>
        </div>
    ) : null;

    if (results.name_query) {
        return named;
    }

    return (
        <>
            <div className="count-row">
                <div className="meta">
                    <span className="n">{results.count}</span> talents match
                </div>
                <div className="meta">Sorted by best match</div>
            </div>

            <div className="applied">
                {excludesNobody(results) ? (
                    <span className="c">No hard constraints — nobody excluded</span>
                ) : (
                    <>
                        {results.applied.map((constraint) => (
                            <span className="c" key={`${constraint.source}-${constraint.label}`}>
                                <b>{constraint.label}</b>
                            </span>
                        ))}
                        <span className="c">
                            {results.eligible} of {results.total} eligible
                        </span>
                    </>
                )}
            </div>

            {named}

            {results.unknown_name ? (
                <div className="hint">
                    No talent named <b>{phrase}</b>. Showing talents that match it as a description
                    instead.
                </div>
            ) : null}

            {results.talents.length ? (
                <>
                    {named ? (
                        <div className="divider-row">
                            <span>Other talents matching the description</span>
                        </div>
                    ) : null}
                    <div className="grid">
                        {results.talents.map((talent) => (
                            <ScoredCard
                                key={talent.id}
                                talent={talent}
                                {...shortlisting(talent.id)}
                            />
                        ))}
                    </div>
                </>
            ) : (
                <div className="state">
                    <h2>No talents match all your filters</h2>
                    <p>Wise suggests close matches. You decide who goes on the shortlist.</p>
                    <div className="suggest">
                        {results.suggestions.map((suggestion) => (
                            <button key={suggestion.label} onClick={() => onSuggestion(suggestion)}>
                                {suggestion.label}
                            </button>
                        ))}
                    </div>
                </div>
            )}
        </>
    );
}

type CardProps = {
    shortlisted: boolean;
    onShortlist: () => void;
};

function ScoredCard({ talent, ...card }: { talent: ScoredTalent } & CardProps) {
    const tag = castingTag(talent);
    const height = heightLabel(talent);

    return (
        <TalentCard
            talent={talent}
            badge={
                talent.ranked ? (
                    <span className="match" title={matchBreakdown(talent)}>
                        {talent.match_percent}%
                    </span>
                ) : null
            }
            tags={
                <>
                    {tag ? <span className="tag">{tag}</span> : null}
                    {height ? <span className="tag">{height}</span> : null}
                </>
            }
            {...card}
        />
    );
}

function NameCard({ match, ...card }: { match: NameMatch } & CardProps) {
    const height = heightLabel(match);

    return (
        <TalentCard
            talent={match}
            badge={<span className="kind">{nameKindLabel(match.kind)}</span>}
            tags={height ? <span className="tag">{height}</span> : null}
            {...card}
        />
    );
}
