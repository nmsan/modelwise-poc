import { router } from '@inertiajs/react';

import { TalentSearchContract } from '@/modules/discovery/use-cases/contracts/TalentSearchContract';
import { Visitor, talentSearchOver } from '@/modules/discovery/io/data-access/TalentSearchInertia';

export function createTalentSearch(): TalentSearchContract {
    return talentSearchOver(router as unknown as Visitor);
}
