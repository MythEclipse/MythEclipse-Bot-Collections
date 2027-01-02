import { Head } from '@inertiajs/react';
import * as React from 'react';
import { useLocale } from '../lib/i18n';

const SITE_URL = 'https://dcbot.asepharyana.my.id';
const SITE_NAME = 'MythEclipse Bot Collections';
const DEFAULT_IMAGE = `${SITE_URL}/og-image.png`;
type SeoHeadProps = {
    title: string;
    description?: string;
    path?: string;
    noindex?: boolean;
};

/** Shared per-page SEO meta tags (canonical, Open Graph, Twitter Card, robots). */
export function SeoHead({ title, description, path = '/', noindex = false }: SeoHeadProps): React.ReactElement {
    const { t, locale } = useLocale();
    const pageDescription = description ?? t('landing.seo.description');
    const canonical = `${SITE_URL}${path.startsWith('/') ? path : `/${path}`}`;

    return (
        <Head title={title}>
            <meta head-key="meta-description" name="description" content={pageDescription} />
            <meta head-key="meta-robots" name="robots" content={noindex ? 'noindex, follow' : 'index, follow'} />
            <link head-key="canonical" rel="canonical" href={canonical} />
            <meta head-key="meta-og:locale" property="og:locale" content={locale === 'id' ? 'id_ID' : 'en_US'} />
            <meta
                head-key="meta-og:locale:alternate"
                property="og:locale:alternate"
                content={locale === 'id' ? 'en_US' : 'id_ID'}
            />
            <meta head-key="meta-og:site_name" property="og:site_name" content={SITE_NAME} />
            <meta head-key="meta-og:title" property="og:title" content={title} />
            <meta head-key="meta-og:description" property="og:description" content={pageDescription} />
            <meta head-key="meta-og:url" property="og:url" content={canonical} />
            <meta head-key="meta-og:image" property="og:image" content={DEFAULT_IMAGE} />
            <meta head-key="meta-og:image:alt" property="og:image:alt" content={t('seo.imageAlt')} />
            <meta head-key="meta-twitter:card" name="twitter:card" content="summary_large_image" />
            <meta head-key="meta-twitter:title" name="twitter:title" content={title} />
            <meta head-key="meta-twitter:description" name="twitter:description" content={pageDescription} />
            <meta head-key="meta-twitter:image" name="twitter:image" content={DEFAULT_IMAGE} />
            <meta head-key="meta-twitter:image:alt" name="twitter:image:alt" content={t('seo.imageAlt')} />
        </Head>
    );
}
