import { useState } from 'react';

import { SearchResults, explain } from '@/modules/discovery/entities/SearchResults';
import { CloseIcon, SendIcon } from '@/modules/discovery/io/ui/components/Icons';

type Props = {
    results: SearchResults | null;
    open: boolean;
    onOpen: () => void;
    onClose: () => void;
    onWiden: () => void;
    onPhotosOnly: () => void;
    onAsk: (question: string) => void;
};

export default function WiseDock({
    results,
    open,
    onOpen,
    onClose,
    onWiden,
    onPhotosOnly,
    onAsk,
}: Props) {
    const [question, setQuestion] = useState('');
    const [asked, setAsked] = useState('Looking at this search');

    const send = () => {
        const asking = question.trim();

        if (!asking) {
            return;
        }

        setQuestion('');
        onAsk(asking);
    };

    return (
        <div className="dock">
            <button className="dock-bar" hidden={open} onClick={onOpen}>
                <span className="grip" aria-hidden="true" />
                <span className="dock-status">
                    <span className="dot-live" aria-hidden="true" />
                    <span>Wise is watching this search</span>
                </span>
            </button>

            <section className="wise" aria-label="Ask Wise" hidden={!open}>
                <button className="grab" aria-label="Close Wise" onClick={onClose}>
                    <span className="grip" aria-hidden="true" />
                </button>
                <div className="wise-head">
                    <div className="wise-title">
                        Ask Wise<span>.</span>
                    </div>
                    <span className="looking">Looking at</span>
                    <span className="context">
                        {results?.count ? `${results.count} results` : 'Talent search'}
                    </span>
                    <div className="grow" />
                    <button className="wise-close" aria-label="Close Wise" onClick={onClose}>
                        <CloseIcon />
                    </button>
                </div>
                <div className="wise-body">
                    <div className="wise-thread">
                        {results ? <Explanation results={results} asked={asked} /> : <Greeting />}
                    </div>
                    <div className="wise-side">
                        <div className="group-label">Suggestions</div>
                        <div className="tips">
                            {results?.intent.terms ? (
                                <button onClick={() => setAsked('Why these results?')}>
                                    Why these results?
                                </button>
                            ) : null}
                            <button onClick={onWiden}>Widen the search</button>
                            <button onClick={onPhotosOnly}>Only talents with photos</button>
                        </div>
                        <label className="ask">
                            <span className="sr-only">Message Wise</span>
                            <input
                                type="text"
                                value={question}
                                placeholder="Type your question"
                                onChange={(event) => setQuestion(event.target.value)}
                                onKeyDown={(event) => {
                                    if (event.key === 'Enter') {
                                        send();
                                    }
                                }}
                            />
                            <button aria-label="Send" onClick={send}>
                                <SendIcon />
                            </button>
                        </label>
                    </div>
                </div>
            </section>
        </div>
    );
}

function Greeting() {
    return (
        <div className="b">
            Wise sees what is on this screen. Pick a suggestion or type your own question.
        </div>
    );
}

function Explanation({ results, asked }: { results: SearchResults; asked: string }) {
    const explanation = explain(results);

    return (
        <>
            <div className="asked">{asked}</div>
            <div className="agent">Wise</div>
            <div className="t">
                {explanation.count} of {explanation.total} talents, best match first
            </div>
            <div className="b">
                Hard constraints, which exclude: <strong>{explanation.excluding}</strong>.
                <br />
                Ranking signal, which only orders: <strong>{explanation.ranking}</strong>.
                <br />
                {explanation.eligible} talents met the constraints; the top {explanation.count} are
                shown by match.
            </div>
        </>
    );
}
