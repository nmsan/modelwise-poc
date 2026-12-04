import { BellIcon } from '@/modules/discovery/io/ui/components/Icons';

type Props = {
    wiseOpen: boolean;
    onToggleWise: () => void;
};

const SECTIONS = ['Projects', 'Talents', 'Creators', 'Clients', 'Brands'];

export default function AppHeader({ wiseOpen, onToggleWise }: Props) {
    return (
        <header className="top">
            <a className="wordmark" href="#" aria-label="Modelwise home">
                MODELWISE
            </a>
            <nav>
                {SECTIONS.map((section) => (
                    <a key={section} href="#" className={section === 'Talents' ? 'on' : undefined}>
                        {section}
                    </a>
                ))}
            </nav>
            <div className="grow" />
            <button className="icon-btn" aria-label="Notifications">
                <BellIcon />
            </button>
            <button className="wise-btn" aria-expanded={wiseOpen} onClick={onToggleWise}>
                {wiseOpen ? 'Close Wise' : 'Ask Wise'}
            </button>
            <span className="avatar">B</span>
        </header>
    );
}
