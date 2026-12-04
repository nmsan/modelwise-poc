import { bandsWithin } from '@/modules/discovery/entities/AgeBand';

describe('bandsWithin', () => {
    it('selects the bands that fit inside the range', () => {
        expect(bandsWithin('16-54')).toEqual(['18-24', '25-34', '35-44', '45-54']);
    });

    it('leaves out a band that reaches past the range', () => {
        expect(bandsWithin('18-40')).toEqual(['18-24', '25-34']);
    });

    it('includes the open-ended band only when the range is open too', () => {
        expect(bandsWithin('45-120')).toEqual(['45-54', '55+']);
    });

    it('selects nothing for an empty range', () => {
        expect(bandsWithin('')).toEqual([]);
    });
});
