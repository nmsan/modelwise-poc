import { ScoredTalent } from '@/modules/discovery/entities/Talent';

export function matchBreakdown(talent: ScoredTalent): string {
    return [
        `keywords ${talent.text_part}`,
        `meaning ${talent.semantic_part}`,
        `completeness ${talent.completeness_part}`,
    ].join(' · ');
}
