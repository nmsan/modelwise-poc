import { castingTag, heightLabel, initials, placeLine } from '@/modules/discovery/entities/Talent';
import { aTalent } from '@/modules/discovery/testing/TalentFixtures';

describe('initials', () => {
    it('takes the first letter of the first two names', () => {
        expect(initials('Karim Azzoug')).toBe('KA');
    });

    it('takes what there is from a single name', () => {
        expect(initials('Karim')).toBe('K');
    });
});

describe('placeLine', () => {
    it('joins the age and the country', () => {
        expect(placeLine(aTalent({ age: 31, country: 'Netherlands' }))).toBe('31 · Netherlands');
    });

    it('leaves out what is not recorded', () => {
        expect(placeLine(aTalent({ age: null, country: 'Netherlands' }))).toBe('Netherlands');
    });
});

describe('castingTag', () => {
    it('shows the first casting tag only', () => {
        expect(castingTag(aTalent({ tag_text: 'Catwalk, Editorial' }))).toBe('Catwalk');
    });

    it('has nothing to show when no tags are recorded', () => {
        expect(castingTag(aTalent({ tag_text: '' }))).toBeUndefined();
    });
});

describe('heightLabel', () => {
    it('rounds the height to whole centimetres', () => {
        expect(heightLabel(aTalent({ height: 175.4 }))).toBe('175cm');
    });

    it('has nothing to show when no height is recorded', () => {
        expect(heightLabel(aTalent({ height: null }))).toBeUndefined();
    });
});
