import { Link } from '@inertiajs/react';
import * as React from 'react';
import { useLocale } from '../lib/i18n';
import type { BotProduct } from '../lib/types';

/**
 * The card carries the bot's own accent from the API payload, so a new bot
 * brings its own hue without a stylesheet change.
 */
export function ProductCard({ bot }: { bot: BotProduct }): React.ReactElement {
    const { t } = useLocale();
    const available = bot.status === 'available';

    return (
        <article className="product-card" style={{ '--accent': bot.accent } as React.CSSProperties}>
            <div className="product-head">
                <h3>{bot.name}</h3>
                <span className="product-status">{available ? t('product.available') : t('product.comingSoon')}</span>
            </div>
            <p className="product-tagline">{bot.tagline}</p>
            <p>{bot.description}</p>
            {bot.command && <code className="product-command">{bot.command}</code>}
            {available &&
                (bot.dashboardUrl?.startsWith('http://') || bot.dashboardUrl?.startsWith('https://') ? (
                    <a className="product-link" href={bot.dashboardUrl} target="_blank" rel="noreferrer">
                        {t('product.manage')}
                    </a>
                ) : (
                    <Link className="product-link" href="/dashboard">
                        {t('product.manage')}
                    </Link>
                ))}
        </article>
    );
}
