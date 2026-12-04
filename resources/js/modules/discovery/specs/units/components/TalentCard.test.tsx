import { fireEvent, render, screen } from '@testing-library/react';

import TalentCard from '@/modules/discovery/io/ui/components/TalentCard';
import { aTalent } from '@/modules/discovery/testing/TalentFixtures';

describe('TalentCard', () => {
    it('shows the talent and where they are', () => {
        render(
            <TalentCard
                talent={aTalent({ name: 'Joelle Glas', age: 31, country: 'Netherlands' })}
                shortlisted={false}
                onShortlist={jest.fn()}
            />,
        );

        expect(screen.getByText('Joelle Glas')).toBeInTheDocument();
        expect(screen.getByText('31 · Netherlands')).toBeInTheDocument();
    });

    it('falls back to initials when the talent has no photo', () => {
        render(
            <TalentCard
                talent={aTalent({ name: 'Karim Azzoug', profile_picture: null })}
                shortlisted={false}
                onShortlist={jest.fn()}
            />,
        );

        expect(screen.getByText('KA')).toBeInTheDocument();
        expect(screen.queryByRole('img')).not.toBeInTheDocument();
    });

    it('falls back to initials when the photo cannot be loaded', () => {
        render(
            <TalentCard
                talent={aTalent({ name: 'Karim Azzoug', profile_picture: 'photos/karim' })}
                shortlisted={false}
                onShortlist={jest.fn()}
            />,
        );

        fireEvent.error(screen.getByRole('img'));

        expect(screen.getByText('KA')).toBeInTheDocument();
    });

    it('says whether the talent is on the role, and offers the other move', () => {
        const { rerender } = render(
            <TalentCard talent={aTalent()} shortlisted={false} onShortlist={jest.fn()} />,
        );

        expect(screen.getByRole('button', { name: 'Add to role' })).toBeInTheDocument();

        rerender(<TalentCard talent={aTalent()} shortlisted onShortlist={jest.fn()} />);

        expect(screen.getByRole('button', { name: 'On shortlist' })).toBeInTheDocument();
    });

    it('shortlists the talent when the button is pressed', () => {
        const onShortlist = jest.fn();
        render(<TalentCard talent={aTalent()} shortlisted={false} onShortlist={onShortlist} />);

        fireEvent.click(screen.getByRole('button', { name: 'Add to role' }));

        expect(onShortlist).toHaveBeenCalled();
    });
});
