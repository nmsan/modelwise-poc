import { Role } from '@/modules/discovery/entities/Shortlist';
import { ActiveRolesContract } from '@/modules/discovery/use-cases/contracts/ActiveRolesContract';

export const A_LEAD_ROLE: Role = {
    id: 'lead',
    name: 'Lead — spring campaign',
    project: 'Northwell · Brussels',
};

export const A_SUPPORTING_ROLE: Role = {
    id: 'supporting',
    name: 'Supporting male',
    project: 'Northwell · Brussels',
};

export class FakeActiveRoles implements ActiveRolesContract {
    public roles: Role[];

    constructor(roles: Role[] = [A_LEAD_ROLE, A_SUPPORTING_ROLE]) {
        this.roles = roles;
    }

    public all = (): Role[] => this.roles;
}
