import {
    KeyValueStorage,
    SHORTLISTS_KEY,
    shortlistStoreOver,
} from '@/modules/discovery/io/data-access/ShortlistStoreBrowser';

class MemoryStorage implements KeyValueStorage {
    public items: Record<string, string> = {};
    public refuses = false;

    public getItem = (key: string) => {
        if (this.refuses) {
            throw new Error('storage is blocked');
        }

        return this.items[key] ?? null;
    };

    public setItem = (key: string, value: string) => {
        if (this.refuses) {
            throw new Error('storage is blocked');
        }

        this.items[key] = value;
    };
}

describe('shortlistStoreOver', () => {
    it('writes the shortlists under one key and reads them back', () => {
        const storage = new MemoryStorage();
        const store = shortlistStoreOver(storage);

        store.write({ lead: [7] });

        expect(JSON.parse(storage.items[SHORTLISTS_KEY])).toEqual({ lead: [7] });
        expect(store.read()).toEqual({ lead: [7] });
    });

    it('starts from nothing when the browser has stored nothing', () => {
        expect(shortlistStoreOver(new MemoryStorage()).read()).toEqual({});
    });

    it('starts from nothing when what was stored cannot be parsed', () => {
        const storage = new MemoryStorage();
        storage.items[SHORTLISTS_KEY] = 'not json';

        expect(shortlistStoreOver(storage).read()).toEqual({});
    });

    it('survives a browser that refuses storage', () => {
        const storage = new MemoryStorage();
        storage.refuses = true;
        const store = shortlistStoreOver(storage);

        expect(store.read()).toEqual({});
        expect(() => store.write({ lead: [7] })).not.toThrow();
    });
});
