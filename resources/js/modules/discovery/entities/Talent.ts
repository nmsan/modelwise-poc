export type Talent = {
    id: number;
    name: string;
    gender: string | null;
    age: number | null;
    height: number | null;
    country: string | null;
    city: string | null;
    hair_color: string | null;
    eye_color: string | null;
    tag_text: string;
    profile: string;
    profile_picture: string | null;
};

export type ScoredTalent = Talent & {
    match_percent: number;
    text_part: number;
    semantic_part: number;
    completeness_part: number;
    ranked: boolean;
};

export type NameKind = 'exact' | 'partial' | 'close';

export type NameMatch = Talent & { kind: NameKind };

export function initials(name: string): string {
    return name
        .split(/\s+/)
        .slice(0, 2)
        .map((word) => word[0] ?? '')
        .join('')
        .toUpperCase();
}

export function placeLine(talent: Talent): string {
    return [talent.age, talent.country].filter(Boolean).join(' · ');
}

export function castingTag(talent: Talent): string | undefined {
    return talent.tag_text.split(', ').filter(Boolean)[0];
}

export function heightLabel(talent: Talent): string | undefined {
    return talent.height ? `${Math.round(talent.height)}cm` : undefined;
}
