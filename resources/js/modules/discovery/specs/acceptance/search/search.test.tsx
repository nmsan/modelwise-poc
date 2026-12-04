import { act, renderHook } from '@testing-library/react';
import { defineFeature, loadFeature } from 'jest-cucumber';

import { SearchQuery, activeFilterCount } from '@/modules/discovery/entities/SearchQuery';
import { FakeTalentSearch } from '@/modules/discovery/testing/FakeTalentSearch';
import { NOTHING_SEARCHED } from '@/modules/discovery/testing/TalentFixtures';
import { useTalentSearch } from '@/modules/discovery/use-cases/useTalentSearch';

const feature = loadFeature(
    'resources/js/modules/discovery/specs/acceptance/search/search.feature',
    {
        errors: {
            scenariosMustMatchFeatureFile: true,
            stepsMustMatchFeatureFile: true,
            allowScenariosNotInFeatureFile: false,
        },
    },
);

defineFeature(feature, (test) => {
    let roster: FakeTalentSearch;
    let hook: { current: ReturnType<typeof useTalentSearch> };

    const open = (submitted: SearchQuery = NOTHING_SEARCHED) => {
        roster = new FakeTalentSearch();
        hook = renderHook(() => useTalentSearch(roster, submitted)).result;
    };

    const describe = (phrase: string) => act(() => hook.current.describe(phrase));
    const runTheSearch = () => act(() => hook.current.searchAsDescribed());
    const pickExample = (brief: string) => act(() => hook.current.searchFor(brief));
    const filterToFemale = () =>
        act(() => hook.current.submit({ ...hook.current.query, genders: ['female'] }));

    const searchedFor = (phrase: string) => {
        open();
        describe(phrase);
        runTheSearch();
    };

    const submitted = (): SearchQuery => roster.last;

    test('A description is only searched when the caster asks for it', ({
        given,
        when,
        then,
    }) => {
        given('nothing has been searched yet', () => open());
        when(/^the caster describes "(.*)"$/, (phrase: string) => describe(phrase));
        then('no search has been submitted', () => {
            expect(roster.submitted).toHaveLength(0);
        });
    });

    test('Running the search submits the description as written', ({ given, when, and, then }) => {
        given('nothing has been searched yet', () => open());
        when(/^the caster describes "(.*)"$/, (phrase: string) => describe(phrase));
        and('the caster runs the search', () => runTheSearch());
        then(/^the search submitted reads "(.*)"$/, (phrase: string) => {
            expect(submitted().q).toBe(phrase);
        });
    });

    test('An example brief is searched as soon as it is chosen', ({ given, when, then }) => {
        given('nothing has been searched yet', () => open());
        when(/^the caster picks the example "(.*)"$/, (brief: string) => pickExample(brief));
        then(/^the search submitted reads "(.*)"$/, (phrase: string) => {
            expect(submitted().q).toBe(phrase);
        });
    });

    test('A filter is applied without retyping the description', ({ given, when, then, and }) => {
        given(/^the caster has searched for "(.*)"$/, (phrase: string) => searchedFor(phrase));
        when('the caster filters to female', () => filterToFemale());
        then(/^the search submitted reads "(.*)"$/, (phrase: string) => {
            expect(submitted().q).toBe(phrase);
        });
        and('the search submitted is limited to female', () => {
            expect(submitted().genders).toEqual(['female']);
        });
    });

    test('Widening drops every filter and keeps the description', ({
        given,
        and,
        when,
        then,
    }) => {
        given(/^the caster has searched for "(.*)"$/, (phrase: string) => searchedFor(phrase));
        and('the caster filters to female', () => filterToFemale());
        when('the caster widens the search', () => act(() => hook.current.widen()));
        then(/^the search submitted reads "(.*)"$/, (phrase: string) => {
            expect(submitted().q).toBe(phrase);
        });
        and('the search submitted has no filters', () => {
            expect(activeFilterCount(submitted())).toBe(0);
        });
    });

    test('A relaxation offered on an empty result is applied to the filters', ({
        given,
        and,
        when,
        then,
    }) => {
        given(/^the caster has searched for "(.*)"$/, (phrase: string) => searchedFor(phrase));
        and('the caster filters to female', () => filterToFemale());
        when('the caster accepts the suggestion to search any gender', () =>
            act(() =>
                hook.current.relaxWith({ label: 'Any gender', apply: { gender: '' } }),
            ),
        );
        then('the search submitted has no filters', () => {
            expect(activeFilterCount(submitted())).toBe(0);
        });
    });

    test('Widening the age range selects every band inside it', ({ given, when, then }) => {
        given('nothing has been searched yet', () => open());
        when(/^the caster accepts the suggestion to widen the age range to (.*)$/, (range: string) =>
            act(() =>
                hook.current.relaxWith({
                    label: `Widen age to ${range}`,
                    apply: { age: range },
                }),
            ),
        );
        then(/^the age bands searched are "(.*)"$/, (bands: string) => {
            expect(submitted().ages.join(', ')).toBe(bands);
        });
    });

    test('A question asked of Wise becomes the search', ({ given, when, then }) => {
        given(/^the caster has searched for "(.*)"$/, (phrase: string) => searchedFor(phrase));
        when(/^the caster asks Wise for "(.*)"$/, (question: string) => pickExample(question));
        then(/^the search submitted reads "(.*)"$/, (phrase: string) => {
            expect(submitted().q).toBe(phrase);
        });
    });

    test('The page reports that it is searching until results arrive', ({
        given,
        and,
        when,
        then,
    }) => {
        given('nothing has been searched yet', () => open());
        and('the roster answers slowly', () => {
            roster.answersOnlyWhenReleased = true;
        });
        when(/^the caster picks the example "(.*)"$/, (brief: string) => pickExample(brief));
        then('the page reports that it is searching', () => {
            expect(hook.current.isSearching).toBe(true);
        });
        when('the roster answers', () => act(() => roster.release()));
        then('the page no longer reports that it is searching', () => {
            expect(hook.current.isSearching).toBe(false);
        });
    });
});
