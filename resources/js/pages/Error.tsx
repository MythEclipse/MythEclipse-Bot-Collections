import { Link } from '@inertiajs/react';
import * as React from 'react';
import { SeoHead } from '../components/SeoHead';
import { useLocale } from '../lib/i18n';
import { Shell } from '../layouts/Shell';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props): React.ReactElement {
    const { t } = useLocale();
    const notFound = error.status === 404;

    return (
        <Shell>
            <SeoHead
                title={notFound ? `${t('notFound.h1')} — MythEclipse Bot Collections` : `Error ${error.status}`}
                description={notFound ? 'The requested page could not be found.' : error.message}
                noindex
            />
            <main className="legal container" id="main">
                <h1>{notFound ? t('notFound.h1') : `${error.status}`}</h1>
                <p className="legal-date">
                    {notFound ? (
                        <>
                            {t('notFound.body')} <Link href="/">{t('notFound.back')}</Link>.
                        </>
                    ) : (
                        error.message
                    )}
                </p>
            </main>
        </Shell>
    );
}
