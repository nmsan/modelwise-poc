export const AGE_BANDS = ['18-24', '25-34', '35-44', '45-54', '55+'];

const OPEN_ENDED_UPPER_BOUND = 120;

export function bandsWithin(range: string): string[] {
    if (!range) {
        return [];
    }

    const [low, high] = range.split('-').map(Number);

    return AGE_BANDS.filter((band) => {
        const [from, to] = boundsOf(band);

        return from >= low && to <= high;
    });
}

function boundsOf(band: string): [number, number] {
    const [from, to] = band.replace('+', `-${OPEN_ENDED_UPPER_BOUND}`).split('-').map(Number);

    return [from, to];
}
