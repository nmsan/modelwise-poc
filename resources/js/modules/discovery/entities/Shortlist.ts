export type Role = { id: string; name: string; project: string };

export type Shortlists = Record<string, number[]>;

export function emptyShortlists(roles: Role[]): Shortlists {
    return Object.fromEntries(roles.map((role) => [role.id, []]));
}

export function shortlistOf(shortlists: Shortlists, role: string): number[] {
    return shortlists[role] ?? [];
}

export function isShortlisted(shortlists: Shortlists, role: string, talent: number): boolean {
    return shortlistOf(shortlists, role).includes(talent);
}

export function toggledShortlist(
    shortlists: Shortlists,
    role: string,
    talent: number,
): Shortlists {
    const current = shortlistOf(shortlists, role);

    return {
        ...shortlists,
        [role]: current.includes(talent)
            ? current.filter((kept) => kept !== talent)
            : [...current, talent],
    };
}
