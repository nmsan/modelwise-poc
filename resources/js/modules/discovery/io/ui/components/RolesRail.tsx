import { Role, Shortlists, shortlistOf } from '@/modules/discovery/entities/Shortlist';

type Props = {
    roles: Role[];
    shortlists: Shortlists;
    activeRole: string;
    onSelectRole: (role: string) => void;
};

export default function RolesRail({ roles, shortlists, activeRole, onSelectRole }: Props) {
    return (
        <aside className="roles" aria-label="Active roles">
            <div className="roles-head">
                <div className="aside-title">Active roles</div>
                <button className="manage">Manage</button>
            </div>
            <div className="roles-hint">Pick a role, then add talents to its shortlist.</div>
            {roles.map((role) => (
                <button
                    key={role.id}
                    className="role"
                    aria-pressed={role.id === activeRole}
                    onClick={() => onSelectRole(role.id)}
                >
                    <span className="role-text">
                        <span className="n">{role.name}</span>
                        <span className="p">{role.project}</span>
                    </span>
                    <span className="c">{shortlistOf(shortlists, role.id).length}</span>
                </button>
            ))}
        </aside>
    );
}
