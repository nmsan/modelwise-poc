import { Shortlists } from '@/modules/discovery/entities/Shortlist';

export interface ShortlistStoreContract {
    read(): Shortlists;
    write(shortlists: Shortlists): void;
}
