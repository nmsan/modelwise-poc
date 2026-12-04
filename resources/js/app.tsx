import { createInertiaApp } from '@inertiajs/react';
import type { ResolvedComponent } from '@inertiajs/react';
import { resolvePageComponent } from 'laravel-vite-plugin/inertia-helpers';
import { createRoot } from 'react-dom/client';

import '../css/app.css';

const views = import.meta.glob<ResolvedComponent>('./modules/*/io/ui/*View.tsx');

createInertiaApp({
    title: (title) => (title ? `${title} — Modelwise` : 'Modelwise'),
    progress: { color: '#18B870' },
    resolve: (name) => {
        const [context, view] = name.split('/');

        return resolvePageComponent(`./modules/${context}/io/ui/${view}View.tsx`, views);
    },
    setup({ el, App, props }) {
        createRoot(el).render(<App {...props} />);
    },
});
