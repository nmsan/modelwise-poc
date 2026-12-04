import { ShortlistStoreContract } from '@/modules/discovery/use-cases/contracts/ShortlistStoreContract';
import { shortlistStoreOver } from '@/modules/discovery/io/data-access/ShortlistStoreBrowser';

export function createShortlistStore(): ShortlistStoreContract {
    return shortlistStoreOver(localStorage);
}
