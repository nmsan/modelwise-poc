import { act, renderHook } from '@testing-library/react';
import { defineFeature, loadFeature } from 'jest-cucumber';

import { shortlistOf } from '@/modules/discovery/entities/Shortlist';
import {
    A_LEAD_ROLE,
    A_SUPPORTING_ROLE,
    FakeActiveRoles,
} from '@/modules/discovery/testing/FakeActiveRoles';
import { FakeShortlistStore } from '@/modules/discovery/testing/FakeShortlistStore';
import { useShortlist } from '@/modules/discovery/use-cases/useShortlist';

const feature = loadFeature(
    'resources/js/modules/discovery/specs/acceptance/shortlist/shortlist.feature',
    {
        errors: {
            scenariosMustMatchFeatureFile: true,
            stepsMustMatchFeatureFile: true,
            allowScenariosNotInFeatureFile: false,
        },
    },
);

defineFeature(feature, (test) => {
    let store: FakeShortlistStore;
    let hook: { current: ReturnType<typeof useShortlist> };

    const open = (saved = {}) => {
        store = new FakeShortlistStore(saved);
        hook = renderHook(() => useShortlist(new FakeActiveRoles(), store)).result;
    };

    const shortlist = (talent: number) => act(() => hook.current.toggleShortlisted(talent));

    test('A talent is added to the role being cast', ({ given, when, then }) => {
        given('a caster casting a lead role', () => open());
        when(/^the caster shortlists talent (\d+)$/, (talent: string) => shortlist(Number(talent)));
        then(/^talent (\d+) is on the lead role's shortlist$/, (talent: string) => {
            expect(hook.current.isShortlisted(Number(talent))).toBe(true);
        });
    });

    test('A talent is taken off the shortlist by shortlisting again', ({
        given,
        and,
        when,
        then,
    }) => {
        given('a caster casting a lead role', () => open());
        and(/^the caster shortlists talent (\d+)$/, (talent: string) => shortlist(Number(talent)));
        when(/^the caster shortlists talent (\d+)$/, (talent: string) => shortlist(Number(talent)));
        then(/^talent (\d+) is not on the lead role's shortlist$/, (talent: string) => {
            expect(hook.current.isShortlisted(Number(talent))).toBe(false);
        });
    });

    test('Each role keeps its own shortlist', ({ given, and, when, then }) => {
        given('a caster casting a lead role', () => open());
        and(/^the caster shortlists talent (\d+)$/, (talent: string) => shortlist(Number(talent)));
        when('the caster switches to the supporting role', () =>
            act(() => hook.current.selectRole(A_SUPPORTING_ROLE.id)),
        );
        then(/^talent (\d+) is not on the supporting role's shortlist$/, (talent: string) => {
            expect(hook.current.isShortlisted(Number(talent))).toBe(false);
        });
        and(/^the lead role still counts (\d+) talent$/, (count: string) => {
            expect(shortlistOf(hook.current.shortlists, A_LEAD_ROLE.id)).toHaveLength(
                Number(count),
            );
        });
    });

    test('A shortlist from an earlier visit is restored', ({ given, then }) => {
        given(/^a caster whose lead role already holds talent (\d+)$/, (talent: string) =>
            open({ [A_LEAD_ROLE.id]: [Number(talent)] }),
        );
        then(/^talent (\d+) is on the lead role's shortlist$/, (talent: string) => {
            expect(hook.current.isShortlisted(Number(talent))).toBe(true);
        });
    });

    test('Every change is saved for the next visit', ({ given, when, then }) => {
        given('a caster casting a lead role', () => open());
        when(/^the caster shortlists talent (\d+)$/, (talent: string) => shortlist(Number(talent)));
        then(/^the saved lead shortlist holds talent (\d+)$/, (talent: string) => {
            expect(shortlistOf(store.saved, A_LEAD_ROLE.id)).toEqual([Number(talent)]);
        });
    });
});
