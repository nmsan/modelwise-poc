import { matchBreakdown } from '@/modules/discovery/io/ui/view-models/matchBreakdown';
import { nameKindLabel } from '@/modules/discovery/io/ui/view-models/nameKindLabel';
import { aRankedTalent } from '@/modules/discovery/testing/TalentFixtures';

describe('nameKindLabel', () => {
    it('spells out the fuzzy match rather than showing its code', () => {
        expect(nameKindLabel('close')).toBe('closest match');
    });

    it('leaves an exact or partial hit as it reads', () => {
        expect(nameKindLabel('exact')).toBe('exact');
        expect(nameKindLabel('partial')).toBe('partial');
    });
});

describe('matchBreakdown', () => {
    it('names the three parts behind a match percentage', () => {
        const breakdown = matchBreakdown(
            aRankedTalent({ text_part: 0.4, semantic_part: 0.9, completeness_part: 0.3 }),
        );

        expect(breakdown).toBe('keywords 0.4 · meaning 0.9 · completeness 0.3');
    });
});
