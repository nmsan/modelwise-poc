import { excludesNobody, explain } from '@/modules/discovery/entities/SearchResults';
import { someResults } from '@/modules/discovery/testing/TalentFixtures';

describe('explain', () => {
    it('separates what excluded from what only ranked', () => {
        const explanation = explain(someResults());

        expect(explanation.excluding).toBe('height from 175cm');
        expect(explanation.ranking).toBe('edgy, swimwear');
    });

    it('says plainly when nothing excluded anyone', () => {
        expect(explain(someResults({ applied: [] })).excluding).toBe('none');
    });

    it('carries the counts the caster is shown', () => {
        const explanation = explain(someResults({ count: 24, eligible: 503, total: 2817 }));

        expect(explanation).toMatchObject({ count: 24, eligible: 503, total: 2817 });
    });
});

describe('excludesNobody', () => {
    it('is true when the search applied no hard constraint', () => {
        expect(excludesNobody(someResults({ applied: [] }))).toBe(true);
    });

    it('is false as soon as one constraint applies', () => {
        expect(excludesNobody(someResults())).toBe(false);
    });
});
