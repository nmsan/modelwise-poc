import { Role } from '@/modules/discovery/entities/Shortlist';
import { ActiveRolesContract } from '@/modules/discovery/use-cases/contracts/ActiveRolesContract';

const ROLES: Role[] = [
    { id: 'r1', name: 'Lead — spring campaign', project: 'Northwell · Brussels' },
    { id: 'r2', name: 'Supporting male', project: 'Northwell · Brussels' },
    { id: 'r3', name: 'Swimwear editorial', project: 'Maribel · Antwerp' },
];

export function createActiveRoles(): ActiveRolesContract {
    return { all: () => ROLES };
}
