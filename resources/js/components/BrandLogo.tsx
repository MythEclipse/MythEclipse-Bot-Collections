import * as React from 'react';

type BrandLogoProps = {
    size?: 'sm' | 'md' | 'lg';
    showWordmark?: boolean;
    tag?: string;
};

const sizePx: Record<NonNullable<BrandLogoProps['size']>, number> = {
    sm: 28,
    md: 36,
    lg: 52,
};

/** Crisp nearest-neighbor pixelated MythEclipse mark with optional wordmark. */
export function BrandLogo({ size = 'md', showWordmark = true, tag }: BrandLogoProps): React.ReactElement {
    const px = sizePx[size];

    return (
        <span className={`brand-lockup brand-lockup-${size}`}>
            <img
                className="pixel-art brand-mark"
                src="/brand/logo-mark-64.png"
                alt={showWordmark ? '' : 'MythEclipse logo'}
                width={px}
                height={px}
                aria-hidden={showWordmark ? true : undefined}
                decoding="async"
            />
            {showWordmark && (
                <span className="brand-text">
                    <span className="brand-name">MythEclipse</span>
                    {tag && <small className="brand-tag">{tag}</small>}
                </span>
            )}
        </span>
    );
}
