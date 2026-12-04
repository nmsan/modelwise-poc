import { relaxedBy } from '@/modules/discovery/entities/relaxedBy';
import { NOTHING_SEARCHED } from '@/modules/discovery/testing/TalentFixtures';

const FILTERED = {
    ...NOTHING_SEARCHED,
    q: 'edgy brunette',
    genders: ['female'],
    ages: ['25-34'],
    country: 'Belgium',
    hair: 'blond',
};

describe('relaxedBy', () => {
    it('clears the gender the suggestion names and leaves the rest alone', () => {
        const relaxed = relaxedBy(FILTERED, { label: 'Any gender', apply: { gender: '' } });

        expect(relaxed.genders).toEqual([]);
        expect(relaxed.country).toBe('Belgium');
        expect(relaxed.q).toBe('edgy brunette');
    });

    it('widens the age bands to those inside the offered range', () => {
        const relaxed = relaxedBy(FILTERED, {
            label: 'Widen age to 16-54',
            apply: { age: '16-54' },
        });

        expect(relaxed.ages).toEqual(['18-24', '25-34', '35-44', '45-54']);
    });

    it('replaces the description when the suggestion carries one', () => {
        const relaxed = relaxedBy(FILTERED, {
            label: 'Ask Wise to find alternatives',
            apply: { q: 'a warm look', gender: '', age: '', country: '', hair: '' },
        });

        expect(relaxed.q).toBe('a warm look');
        expect(relaxed.ages).toEqual([]);
        expect(relaxed.hair).toBe('');
    });
});
