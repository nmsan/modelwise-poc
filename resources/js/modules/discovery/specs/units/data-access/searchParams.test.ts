import { toSearchParams } from '@/modules/discovery/io/data-access/searchParams';
import { NOTHING_SEARCHED } from '@/modules/discovery/testing/TalentFixtures';

describe('toSearchParams', () => {
    it('sends the description even when it is empty, so the server can tell', () => {
        expect(toSearchParams(NOTHING_SEARCHED)).toEqual({ q: '' });
    });

    it('leaves out every filter that is not set', () => {
        expect(toSearchParams({ ...NOTHING_SEARCHED, q: 'a surfer' })).toEqual({ q: 'a surfer' });
    });

    it('joins the chosen genders and age bands with commas', () => {
        const params = toSearchParams({
            ...NOTHING_SEARCHED,
            genders: ['male', 'female'],
            ages: ['25-34', '35-44'],
        });

        expect(params).toEqual({ q: '', gender: 'male,female', age: '25-34,35-44' });
    });

    it('sends the scope only when it narrows the roster', () => {
        expect(toSearchParams({ ...NOTHING_SEARCHED, scope: 'photos' }).scope).toBe('photos');
        expect(toSearchParams({ ...NOTHING_SEARCHED, scope: 'all' }).scope).toBeUndefined();
    });
});
