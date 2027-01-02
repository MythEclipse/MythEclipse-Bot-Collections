import { Link } from '@inertiajs/react';
import * as React from 'react';
import { Arrow } from '../components/Arrow';
import { SeoHead } from '../components/SeoHead';
import { useLocale } from '../lib/i18n';
import { Shell } from '../layouts/Shell';

interface Props {
    error: { status: number; message: string };
}

export default function Error({ error }: Props): React.ReactElement {
    const { t } = useLocale();
    const notFound = error.status === 404;
    return (
        <Shell>
            <SeoHead
                title={notFound ? t('notFound.h1') + ' — MythEclipse' : t('error.title', { status: error.status })}
                description={notFound ? t('notFound.body') : t('error.body')}
                noindex
            />
            <main className="legal error-page container" id="main">
                <span className="error-code" aria-hidden="true">
                    {error.status}
                </span>
                <div>
                    <p className="eyebrow">{notFound ? '404 / MythEclipse' : t('error.label')}</p>
                    <h1>{notFound ? t('notFound.h1') : t('error.label')}</h1>
                    <p className="lead">{notFound ? t('notFound.body') : t('error.body')}</p>
                    <Link className="button" href="/">
                        {t('notFound.back')}
                        <Arrow />
                    </Link>
                </div>
            </main>
        </Shell>
    );
}
