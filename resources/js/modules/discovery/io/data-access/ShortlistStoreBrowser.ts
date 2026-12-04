import { Shortlists } from '@/modules/discovery/entities/Shortlist';
import { ShortlistStoreContract } from '@/modules/discovery/use-cases/contracts/ShortlistStoreContract';

export const SHORTLISTS_KEY = 'shortlists';

export type KeyValueStorage = {
    getItem(key: string): string | null;
    setItem(key: string, value: string): void;
};

export function shortlistStoreOver(storage: KeyValueStorage): ShortlistStoreContract {
    return {
        read(): Shortlists {
            try {
                return JSON.parse(storage.getItem(SHORTLISTS_KEY) ?? '{}');
            } catch {
                return {};
            }
        },

        write(shortlists: Shortlists) {
            try {
                storage.setItem(SHORTLISTS_KEY, JSON.stringify(shortlists));
            } catch {
                return;
            }
        },
    };
}
