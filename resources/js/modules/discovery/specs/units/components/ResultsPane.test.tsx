import { fireEvent, render, screen } from '@testing-library/react';

import ResultsPane from '@/modules/discovery/io/ui/components/ResultsPane';
import { aNameMatch, aRankedTalent, someResults } from '@/modules/discovery/testing/TalentFixtures';

const show = (props: Partial<Parameters<typeof ResultsPane>[0]> = {}) =>
    render(
        <ResultsPane
            results={null}
            phrase=""
            isSearching={false}
            isShortlisted={() => false}
            onShortlist={jest.fn()}
            onExample={jest.fn()}
            onSuggestion={jest.fn()}
            {...props}
        />,
    );

describe('ResultsPane', () => {
    it('invites a description before anything is searched', () => {
        show();

        expect(screen.getByText('Describe who you are looking for')).toBeInTheDocument();
        expect(
            screen.getByRole('button', { name: 'someone who looks like a surfer' }),
        ).toBeInTheDocument();
    });

    it('searches an example when the caster picks one', () => {
        const onExample = jest.fn();
        show({ onExample });

        fireEvent.click(screen.getByRole('button', { name: 'someone who looks like a surfer' }));

        expect(onExample).toHaveBeenCalledWith('someone who looks like a surfer');
    });

    it('says what it is doing while the search runs', () => {
        show({ isSearching: true, results: someResults() });

        expect(screen.getByText('Searching…')).toBeInTheDocument();
        expect(screen.queryByText('Joelle Glas')).not.toBeInTheDocument();
    });

    it('shows the constraints that excluded, with the roster they left', () => {
        show({ results: someResults({ eligible: 503, total: 2817 }) });

        expect(screen.getByText('height from 175cm')).toBeInTheDocument();
        expect(screen.getByText('503 of 2817 eligible')).toBeInTheDocument();
    });

    it('says plainly when nothing was excluded', () => {
        show({ results: someResults({ applied: [] }) });

        expect(screen.getByText('No hard constraints — nobody excluded')).toBeInTheDocument();
    });

    it('offers the relaxations when nobody matched', () => {
        const onSuggestion = jest.fn();
        const suggestion = { label: 'Any gender', apply: { gender: '' } };
        show({ results: someResults({ talents: [], suggestions: [suggestion] }), onSuggestion });

        expect(screen.getByText('No talents match all your filters')).toBeInTheDocument();
        fireEvent.click(screen.getByRole('button', { name: 'Any gender' }));

        expect(onSuggestion).toHaveBeenCalledWith(suggestion);
    });

    it('shows a name hit on its own, with no match percentage', () => {
        show({
            phrase: 'Karim Azzoug',
            results: someResults({
                name_query: true,
                talents: [],
                name_matches: [aNameMatch({ name: 'Karim Azzoug', kind: 'exact' })],
            }),
        });

        expect(screen.getByText('1 talent named “Karim Azzoug”')).toBeInTheDocument();
        expect(screen.getByText('exact')).toBeInTheDocument();
        expect(screen.queryByText(/%$/)).not.toBeInTheDocument();
    });

    it('warns that a name hit ignored the filters that are set', () => {
        show({
            phrase: 'Karim Azzoug',
            results: someResults({
                name_query: true,
                filters_bypassed: true,
                talents: [],
                name_matches: [aNameMatch()],
            }),
        });

        expect(screen.getByText('Shown regardless of your filters')).toBeInTheDocument();
    });

    it('explains itself when a name was not found and the phrase was searched instead', () => {
        show({
            phrase: 'Zzyzx Qwerty',
            results: someResults({ unknown_name: true, talents: [aRankedTalent()] }),
        });

        expect(screen.getByText(/No talent named/)).toBeInTheDocument();
        expect(screen.getByText('Zzyzx Qwerty')).toBeInTheDocument();
    });

    it('carries a match percentage on a ranked talent', () => {
        show({ results: someResults({ talents: [aRankedTalent({ match_percent: 87 })] }) });

        expect(screen.getByText('87%')).toBeInTheDocument();
    });
});
