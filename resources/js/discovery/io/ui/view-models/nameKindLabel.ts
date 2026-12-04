import { NameKind } from '@/discovery/entities/Talent';

const LABELS: Record<NameKind, string> = {
    exact: 'exact',
    partial: 'partial',
    close: 'closest match',
};

export function nameKindLabel(kind: NameKind): string {
    return LABELS[kind];
}
