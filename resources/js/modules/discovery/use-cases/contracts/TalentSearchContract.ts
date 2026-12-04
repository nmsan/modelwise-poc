import { SearchQuery } from '@/modules/discovery/entities/SearchQuery';

export type SearchProgress = {
    onStarted(): void;
    onSettled(): void;
};

export interface TalentSearchContract {
    submit(query: SearchQuery, progress: SearchProgress): void;
}
