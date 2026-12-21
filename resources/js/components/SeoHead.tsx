import { Head } from '@inertiajs/react';
import * as React from 'react';

const SITE_URL = 'https://dcbot.asepharyana.my.id';
const SITE_NAME = 'MythEclipse Bot Collections';
const DEFAULT_DESCRIPTION =
    'MythEclipse Bot Collections — a small set of carefully built Discord bots. Booster Role gives your boosters cosmetic roles that stay cosmetic.';
const DEFAULT_IMAGE = `${SITE_URL}/og-image.png`;
const DEFAULT_IMAGE_ALT =
    'MythEclipse Bot Collections — pixelated eclipse bot emblem on dark basalt with lime highlights';

type SeoHeadProps = {
    title: string;
    description?: string;
    path?: string;
    noindex?: boolean;
};

/** Shared per-page SEO meta tags (canonical, Open Graph, Twitter Card, robots). */
export function SeoHead({
    title,
    description = DEFAULT_DESCRIPTION,
    path = '/',
    noindex = false,
}: SeoHeadProps): React.ReactElement {
    const canonical = `${SITE_URL}${path.startsWith('/') ? path : `/${path}`}`;

    return (
        <Head title={title}>
            <meta name="description" content={description} />
            <meta name="robots" content={noindex ? 'noindex, follow' : 'index, follow'} />
            <link rel="canonical" href={canonical} />
            <meta property="og:site_name" content={SITE_NAME} />
            <meta property="og:title" content={title} />
            <meta property="og:description" content={description} />
            <meta property="og:url" content={canonical} />
            <meta property="og:image" content={DEFAULT_IMAGE} />
            <meta property="og:image:alt" content={DEFAULT_IMAGE_ALT} />
            <meta name="twitter:card" content="summary_large_image" />
            <meta name="twitter:title" content={title} />
            <meta name="twitter:description" content={description} />
            <meta name="twitter:image" content={DEFAULT_IMAGE} />
            <meta name="twitter:image:alt" content={DEFAULT_IMAGE_ALT} />
        </Head>
    );
}
