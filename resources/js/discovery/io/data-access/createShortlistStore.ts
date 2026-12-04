import { ShortlistStoreContract } from '@/discovery/use-cases/contracts/ShortlistStoreContract';
import { shortlistStoreOver } from '@/discovery/io/data-access/ShortlistStoreBrowser';

export function createShortlistStore(): ShortlistStoreContract {
    return shortlistStoreOver(localStorage);
}
