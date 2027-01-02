import { Link } from '@inertiajs/react';
import * as React from 'react';
import { Arrow } from './Arrow';
import { useLocale } from '../lib/i18n';
import type { BotProduct } from '../lib/types';

const badgeByBotId: Record<string, string> = {
    'booster-role': '/brand/badge-booster-role.png',
    gmw: '/brand/badge-gmw.png',
};

export function ProductCard({ bot, index }: { bot: BotProduct; index: number }): React.ReactElement {
    const { t } = useLocale();
    const available = bot.status === 'available';
    const known = bot.id === 'booster-role' || bot.id === 'gmw';
    const destination = bot.dashboardUrl || '/dashboard';
    const external = destination.startsWith('https://') || destination.startsWith('http://');

    return (
        <article className="product-card" style={{ '--accent': bot.accent } as React.CSSProperties}>
            <div className="product-identity">
                <span className="product-index">{String(index + 1).padStart(2, '0')}</span>
                <img
                    className="pixel-art product-badge"
                    src={badgeByBotId[bot.id] ?? '/brand/logo-mark-64.png'}
                    alt=""
                    width={64}
                    height={64}
                    loading="lazy"
                />
                <div>
                    <span className="product-status">
                        <i />
                        {available ? t('product.available') : t('product.comingSoon')}
                    </span>
                    <h3>{bot.name}</h3>
                </div>
            </div>
            <div className="product-description">
                <p className="product-tagline">
                    {known ? t(bot.id === 'gmw' ? 'product.gmw.tagline' : 'product.booster.tagline') : bot.tagline}
                </p>
                <p>{known ? t(bot.id === 'gmw' ? 'product.gmw.body' : 'product.booster.body') : bot.description}</p>
                {bot.command && <code className="product-command">{bot.command}</code>}
            </div>
            <div className="product-action">
                {available &&
                    (external ? (
                        <a className="product-link" href={destination} target="_blank" rel="noreferrer">
                            {t('product.manage')}
                            <Arrow diagonal />
                            <span className="sr-only">{t('product.newTab')}</span>
                        </a>
                    ) : (
                        <Link className="product-link" href={destination}>
                            {t('product.manage')}
                            <Arrow />
                        </Link>
                    ))}
            </div>
        </article>
    );
}
