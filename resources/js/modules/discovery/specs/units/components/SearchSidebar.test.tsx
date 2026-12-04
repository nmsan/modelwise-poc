import { fireEvent, render, screen } from '@testing-library/react';

import { SearchQuery } from '@/modules/discovery/entities/SearchQuery';
import SearchSidebar from '@/modules/discovery/io/ui/components/SearchSidebar';
import { NOTHING_SEARCHED } from '@/modules/discovery/testing/TalentFixtures';

const FILTER_OPTIONS = {
    countries: [{ value: 'Belgium', count: 124 }],
    hair_colours: [{ value: 'blond', count: 451 }],
};

const show = (query: SearchQuery, handlers: Partial<Record<string, jest.Mock>> = {}) => {
    const onDescribe = handlers.onDescribe ?? jest.fn();
    const onRefine = handlers.onRefine ?? jest.fn();
    const onSearch = handlers.onSearch ?? jest.fn();

    render(
        <SearchSidebar
            query={query}
            filters={FILTER_OPTIONS}
            onDescribe={onDescribe}
            onRefine={onRefine}
            onSearch={onSearch}
        />,
    );

    return { onDescribe, onRefine, onSearch };
};

describe('SearchSidebar', () => {
    it('counts the filters that are set, which are the ones that exclude', () => {
        show({ ...NOTHING_SEARCHED, genders: ['female'], country: 'Belgium' });

        expect(screen.getByText('2')).toBeInTheDocument();
    });

    it('does not search while the caster is still typing', () => {
        const { onDescribe, onRefine } = show(NOTHING_SEARCHED);

        fireEvent.change(screen.getByRole('textbox'), { target: { value: 'a surfer' } });

        expect(onDescribe).toHaveBeenCalledWith('a surfer');
        expect(onRefine).not.toHaveBeenCalled();
    });

    it('searches when the caster presses Search', () => {
        const { onSearch } = show(NOTHING_SEARCHED);

        fireEvent.click(screen.getByRole('button', { name: 'Search' }));

        expect(onSearch).toHaveBeenCalled();
    });

    it('searches as soon as a gender is chosen', () => {
        const { onRefine } = show(NOTHING_SEARCHED);

        fireEvent.click(screen.getByRole('checkbox', { name: 'Female' }));

        expect(onRefine).toHaveBeenCalledWith({ ...NOTHING_SEARCHED, genders: ['female'] });
    });

    it('searches as soon as an age band is chosen', () => {
        const { onRefine } = show(NOTHING_SEARCHED);

        fireEvent.click(screen.getByRole('button', { name: '25-34' }));

        expect(onRefine).toHaveBeenCalledWith({ ...NOTHING_SEARCHED, ages: ['25-34'] });
    });

    it('offers the countries and hair colours the roster actually has', () => {
        show(NOTHING_SEARCHED);

        expect(screen.getByRole('option', { name: 'Belgium (124)' })).toBeInTheDocument();
        expect(screen.getByRole('option', { name: 'blond (451)' })).toBeInTheDocument();
    });
});
