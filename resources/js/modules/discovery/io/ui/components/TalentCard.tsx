import { useState } from 'react';
import type { ReactNode } from 'react';

import { Talent, initials, placeLine } from '@/modules/discovery/entities/Talent';

type Props = {
    talent: Talent;
    badge?: ReactNode;
    tags?: ReactNode;
    shortlisted: boolean;
    onShortlist: () => void;
};

const PHOTO_CDN = 'https://mdlws.twic.pics/';

export default function TalentCard({ talent, badge, tags, shortlisted, onShortlist }: Props) {
    return (
        <div className="card">
            <div className="shot">
                <Photo talent={talent} />
                {badge}
            </div>
            <div className="body">
                <div className="name">{talent.name}</div>
                <div className="meta">{placeLine(talent)}</div>
                <div className="tags">{tags}</div>
            </div>
            <button className="add" aria-pressed={shortlisted} onClick={onShortlist}>
                {shortlisted ? 'On shortlist' : 'Add to role'}
            </button>
        </div>
    );
}

function Photo({ talent }: { talent: Talent }) {
    const [failed, setFailed] = useState(false);

    if (!talent.profile_picture || failed) {
        return <span className="initials">{initials(talent.name)}</span>;
    }

    return (
        <img
            src={`${PHOTO_CDN}${talent.profile_picture}?twic=v1/cover=360x450`}
            alt={talent.name}
            loading="lazy"
            onError={() => setFailed(true)}
        />
    );
}
