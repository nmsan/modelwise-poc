import { Role } from '@/modules/discovery/entities/Shortlist';

export interface ActiveRolesContract {
    all(): Role[];
}
