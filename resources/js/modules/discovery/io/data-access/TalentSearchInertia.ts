import { SearchQuery } from '@/modules/discovery/entities/SearchQuery';
import {
    SearchProgress,
    TalentSearchContract,
} from '@/modules/discovery/use-cases/contracts/TalentSearchContract';
import { toSearchParams } from '@/modules/discovery/io/data-access/searchParams';

export const SEARCH_URL = '/';

export type VisitOptions = {
    only: string[];
    preserveState: boolean;
    preserveScroll: boolean;
    replace: boolean;
    onStart(): void;
    onFinish(): void;
};

export type Visitor = {
    get(url: string, params: Record<string, string>, options: VisitOptions): void;
};

export function talentSearchOver(visitor: Visitor): TalentSearchContract {
    return {
        submit(query: SearchQuery, progress: SearchProgress) {
            visitor.get(SEARCH_URL, toSearchParams(query), {
                only: ['query', 'results'],
                preserveState: true,
                preserveScroll: true,
                replace: true,
                onStart: progress.onStarted,
                onFinish: progress.onSettled,
            });
        },
    };
}
