import { Link } from '@inertiajs/react';
import * as React from 'react';
import { SeoHead } from '../components/SeoHead';
import { findLegalApp } from '../legal';
import type { LegalDocumentKind } from '../legal/types';
import { useLocale } from '../lib/i18n';
import { Shell } from '../layouts/Shell';

export default function LegalDocument({ slug, kind }: { slug: string; kind: LegalDocumentKind }): React.ReactElement {
    const { t, locale } = useLocale();
    const app = findLegalApp(slug);

    if (!app) {
        return (
            <Shell>
                <SeoHead
                    title={`${t('legal.notFound.title')} — MythEclipse Bot Collections`}
                    description={t('legal.notFound.subtitle')}
                    path={`/apps/${slug}/${kind}`}
                    noindex
                />
                <LegalShell
                    title={t('legal.notFound.title')}
                    subtitle={t('legal.notFound.subtitle')}
                    body={<NotFoundBody />}
                />
            </Shell>
        );
    }

    const document = app[kind];
    const kindLabel = kind === 'privacy' ? t('legal.index.policy') : t('legal.index.termsLink');

    return (
        <Shell>
            <SeoHead
                title={`${app.name} — ${kindLabel} — MythEclipse Bot Collections`}
                description={t('legal.seo.description', { document: kindLabel, app: app.name })}
                path={`/apps/${app.slug}/${kind}`}
            />
            <LegalShell
                crumb={
                    <>
                        <Link href="/#help">{kind === 'privacy' ? t('legal.privacy') : t('legal.terms')}</Link>
                        <span aria-hidden="true"> / </span>
                        <span>{app.name}</span>
                    </>
                }
                title={`${app.name} — ${kindLabel}`}
                subtitle={`${kind === 'privacy' ? t('legal.updated') : t('legal.effective')}: ${new Date(document.updated + 'T00:00:00Z').toLocaleDateString(locale === 'id' ? 'id-ID' : 'en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })}`}
                notice={locale === 'en' ? null : t('legal.notice')}
                body={<div lang={locale}>{document.body[locale]}</div>}
            />
        </Shell>
    );
}

function NotFoundBody(): React.ReactElement {
    const { t } = useLocale();

    return (
        <p>
            {t('legal.notFound.body.one')} <Link href="/#help">{t('legal.privacy')}</Link>{' '}
            {t('legal.notFound.body.two')} <Link href="/#help">{t('legal.terms')}</Link>
            {t('legal.notFound.body.three')}
        </p>
    );
}

function LegalShell({
    crumb,
    title,
    subtitle,
    notice,
    body,
}: {
    crumb?: React.ReactNode;
    title: string;
    subtitle: string;
    notice?: string | null;
    body: React.ReactNode;
}): React.ReactElement {
    const { t } = useLocale();
    return (
        <main className="legal container" id="main">
            <p className="eyebrow">{t('legal.label')}</p>
            {crumb && <p className="legal-crumb">{crumb}</p>}
            <h1>{title}</h1>
            <p className="legal-date">{subtitle}</p>
            {notice && <p className="legal-notice">{notice}</p>}
            <article>{body}</article>
        </main>
    );
}
