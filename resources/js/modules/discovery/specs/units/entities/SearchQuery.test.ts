import { activeFilterCount, clearedFilters } from '@/modules/discovery/entities/SearchQuery';
import { NOTHING_SEARCHED } from '@/modules/discovery/testing/TalentFixtures';

describe('activeFilterCount', () => {
    it('counts nothing when only a description is given', () => {
        expect(activeFilterCount({ ...NOTHING_SEARCHED, q: 'a surfer' })).toBe(0);
    });

    it('counts every chosen gender and age band', () => {
        const query = { ...NOTHING_SEARCHED, genders: ['male', 'female'], ages: ['25-34'] };

        expect(activeFilterCount(query)).toBe(3);
    });

    it('counts a country, a hair colour and the photo scope once each', () => {
        const query = {
            ...NOTHING_SEARCHED,
            country: 'Belgium',
            hair: 'blond',
            scope: 'photos' as const,
        };

        expect(activeFilterCount(query)).toBe(3);
    });
});

describe('clearedFilters', () => {
    it('keeps the description and drops every filter but the scope', () => {
        const query = {
            q: 'a surfer',
            genders: ['male'],
            ages: ['25-34'],
            country: 'Belgium',
            hair: 'blond',
            scope: 'photos' as const,
        };

        expect(clearedFilters(query)).toEqual({ ...NOTHING_SEARCHED, q: 'a surfer', scope: 'photos' });
    });
});
