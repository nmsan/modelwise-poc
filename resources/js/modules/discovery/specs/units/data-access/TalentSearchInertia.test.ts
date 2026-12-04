import {
    SEARCH_URL,
    VisitOptions,
    Visitor,
    talentSearchOver,
} from '@/modules/discovery/io/data-access/TalentSearchInertia';
import { NOTHING_SEARCHED } from '@/modules/discovery/testing/TalentFixtures';

class RecordingVisitor implements Visitor {
    public url = '';
    public params: Record<string, string> = {};
    public options!: VisitOptions;

    public get = (url: string, params: Record<string, string>, options: VisitOptions) => {
        this.url = url;
        this.params = params;
        this.options = options;
    };
}

const searchFor = (phrase: string) => {
    const visitor = new RecordingVisitor();
    const progress = { onStarted: jest.fn(), onSettled: jest.fn() };

    talentSearchOver(visitor).submit({ ...NOTHING_SEARCHED, q: phrase }, progress);

    return { visitor, progress };
};

describe('talentSearchOver', () => {
    it('visits the search page with the query in the URL', () => {
        const { visitor } = searchFor('a surfer');

        expect(visitor.url).toBe(SEARCH_URL);
        expect(visitor.params).toEqual({ q: 'a surfer' });
    });

    it('reloads only what the search changes, so the filter lists are not refetched', () => {
        const { visitor } = searchFor('a surfer');

        expect(visitor.options.only).toEqual(['query', 'results']);
    });

    it('keeps the sidebar, the scroll position and the history entry in place', () => {
        const { visitor } = searchFor('a surfer');

        expect(visitor.options).toMatchObject({
            preserveState: true,
            preserveScroll: true,
            replace: true,
        });
    });

    it('reports progress through the visit, not before it', () => {
        const { visitor, progress } = searchFor('a surfer');

        expect(progress.onStarted).not.toHaveBeenCalled();
        visitor.options.onStart();
        expect(progress.onStarted).toHaveBeenCalled();
        visitor.options.onFinish();
        expect(progress.onSettled).toHaveBeenCalled();
    });
});
