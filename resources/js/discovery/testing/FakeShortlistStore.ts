import { Shortlists } from '@/discovery/entities/Shortlist';
import { ShortlistStoreContract } from '@/discovery/use-cases/contracts/ShortlistStoreContract';

export class FakeShortlistStore implements ShortlistStoreContract {
    public saved: Shortlists;

    constructor(saved: Shortlists = {}) {
        this.saved = saved;
    }

    public read = (): Shortlists => this.saved;

    public write = (shortlists: Shortlists) => {
        this.saved = shortlists;
    };
}
