import { useCallback, useEffect, useMemo, useState } from 'react';

import { emptyShortlists, isShortlisted, toggledShortlist } from '@/modules/discovery/entities/Shortlist';
import { ActiveRolesContract } from '@/modules/discovery/use-cases/contracts/ActiveRolesContract';
import { ShortlistStoreContract } from '@/modules/discovery/use-cases/contracts/ShortlistStoreContract';

export function useShortlist(roles: ActiveRolesContract, store: ShortlistStoreContract) {
    const all = useMemo(() => roles.all(), [roles]);
    const [shortlists, setShortlists] = useState(() => ({
        ...emptyShortlists(all),
        ...store.read(),
    }));
    const [activeRole, setActiveRole] = useState(all[0].id);

    useEffect(() => store.write(shortlists), [store, shortlists]);

    return {
        roles: all,
        shortlists,
        activeRole,
        selectRole: setActiveRole,
        isShortlisted: (talent: number) => isShortlisted(shortlists, activeRole, talent),
        toggleShortlisted: useCallback(
            (talent: number) =>
                setShortlists((current) => toggledShortlist(current, activeRole, talent)),
            [activeRole],
        ),
    };
}
