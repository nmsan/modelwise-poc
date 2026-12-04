import { readFileSync, readdirSync } from 'fs';
import { join } from 'path';

const DISCOVERY = 'resources/js/modules/discovery';

function filesIn(layer: string): string[] {
    const found: string[] = [];

    const walk = (directory: string) => {
        for (const entry of readdirSync(directory, { withFileTypes: true })) {
            const path = join(directory, entry.name);

            if (entry.isDirectory()) {
                walk(path);
            } else if (path.endsWith('.ts') || path.endsWith('.tsx')) {
                found.push(path);
            }
        }
    };

    walk(join(DISCOVERY, layer));
    expect(found.length).toBeGreaterThan(0);

    return found;
}

function assertNeverMentions(layer: string, forbidden: string[]) {
    for (const file of filesIn(layer)) {
        readFileSync(file, 'utf8')
            .split('\n')
            .forEach((line, index) => {
                const code = line.split('//')[0] ?? '';

                for (const needle of forbidden) {
                    if (code.includes(needle)) {
                        throw new Error(
                            `${file}:${index + 1} — the ${layer} layer may not depend on \`${needle}\`\n    ${line.trim()}`,
                        );
                    }
                }
            });
    }
}

describe('the layer law', () => {
    it('keeps entities free of every other layer', () => {
        assertNeverMentions('entities', [
            '@/modules/discovery/use-cases',
            '@/modules/discovery/io',
            '@/modules/discovery/testing',
        ]);
    });

    it('keeps entities free of the framework', () => {
        assertNeverMentions('entities', ["from 'react'", '@inertiajs', 'localStorage', 'document.']);
    });

    it('keeps use cases away from io, so they are driven by contracts alone', () => {
        assertNeverMentions('use-cases', [
            '@/modules/discovery/io',
            '@/modules/discovery/testing',
            '@inertiajs',
            'localStorage',
        ]);
    });

    it('confines Inertia to the io layer', () => {
        const outside = [...filesIn('entities'), ...filesIn('use-cases')].filter((file) =>
            readFileSync(file, 'utf8').includes('@inertiajs'),
        );

        expect(outside).toEqual([]);
    });

    it('lets only data access reach the router or the browser store', () => {
        for (const file of filesIn('io/ui')) {
            const source = readFileSync(file, 'utf8');

            expect(source.includes('@inertiajs/react')).toBe(file.endsWith('SearchView.tsx'));
            expect(source).not.toContain('localStorage');
        }
    });
});
