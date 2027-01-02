import '@fontsource-variable/inter/wght.css';
import '@fontsource/instrument-serif/latin-400-italic.css';
import '../css/app.css';
import { createInertiaApp } from '@inertiajs/react';
import * as React from 'react';
import { createRoot } from 'react-dom/client';
import { LocaleProvider } from './lib/i18n';

void createInertiaApp({
    resolve: async (name) => {
        const pages = import.meta.glob('./pages/*.tsx') as Record<
            string,
            () => Promise<{ default: React.ComponentType<Record<string, unknown>> }>
        >;
        return (await pages[`./pages/${name}.tsx`]()).default;
    },
    setup({ el, App, props }) {
        createRoot(el).render(
            <LocaleProvider>
                <App {...props} />
            </LocaleProvider>,
        );
    },
    progress: {
        color: '#c6f36b',
    },
});
