import { SearchQuery } from '@/modules/discovery/entities/SearchQuery';
import {
    SearchProgress,
    TalentSearchContract,
} from '@/modules/discovery/use-cases/contracts/TalentSearchContract';

export class FakeTalentSearch implements TalentSearchContract {
    public submitted: SearchQuery[] = [];
    public answersOnlyWhenReleased = false;
    private held: Array<() => void> = [];

    public submit = (query: SearchQuery, progress: SearchProgress) => {
        this.submitted.push(query);
        progress.onStarted();

        if (this.answersOnlyWhenReleased) {
            this.held.push(progress.onSettled);
            return;
        }

        progress.onSettled();
    };

    public release() {
        this.held.splice(0).forEach((settle) => settle());
    }

    public get last(): SearchQuery {
        return this.submitted[this.submitted.length - 1];
    }
}
