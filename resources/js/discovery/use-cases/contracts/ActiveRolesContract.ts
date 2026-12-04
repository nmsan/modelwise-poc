import { Role } from '@/discovery/entities/Shortlist';

export interface ActiveRolesContract {
    all(): Role[];
}
