import { emptyShortlists, isShortlisted, toggledShortlist } from '@/modules/discovery/entities/Shortlist';
import { A_LEAD_ROLE, A_SUPPORTING_ROLE } from '@/modules/discovery/testing/FakeActiveRoles';

describe('emptyShortlists', () => {
    it('gives every role a list of its own', () => {
        expect(emptyShortlists([A_LEAD_ROLE, A_SUPPORTING_ROLE])).toEqual({
            lead: [],
            supporting: [],
        });
    });
});

describe('toggledShortlist', () => {
    it('adds a talent that is not on the role yet', () => {
        expect(toggledShortlist({ lead: [] }, 'lead', 7)).toEqual({ lead: [7] });
    });

    it('removes a talent that is already on the role', () => {
        expect(toggledShortlist({ lead: [7] }, 'lead', 7)).toEqual({ lead: [] });
    });

    it('leaves the other roles untouched', () => {
        expect(toggledShortlist({ lead: [], supporting: [9] }, 'lead', 7)).toEqual({
            lead: [7],
            supporting: [9],
        });
    });
});

describe('isShortlisted', () => {
    it('answers for the role asked about, not another', () => {
        const shortlists = { lead: [7], supporting: [] };

        expect(isShortlisted(shortlists, 'lead', 7)).toBe(true);
        expect(isShortlisted(shortlists, 'supporting', 7)).toBe(false);
    });

    it('answers false for a role with nothing stored', () => {
        expect(isShortlisted({}, 'lead', 7)).toBe(false);
    });
});
