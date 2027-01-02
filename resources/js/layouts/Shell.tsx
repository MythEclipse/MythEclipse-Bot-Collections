import { Link, usePage } from '@inertiajs/react';
import * as React from 'react';
import { Arrow } from '../components/Arrow';
import { BrandLogo } from '../components/BrandLogo';
import { localeNames, locales, useLocale, type Locale } from '../lib/i18n';
import { useTheme } from '../lib/theme';

function Brand({ as }: { as: 'link' | 'text' }): React.ReactElement {
    const { t } = useLocale();
    const content = <BrandLogo size={as === 'link' ? 'md' : 'sm'} tag={t('brand.tag')} />;

    return as === 'link' ? (
        <Link className="brand" href="/">
            {content}
        </Link>
    ) : (
        <span className="brand">{content}</span>
    );
}

function ThemeToggle(): React.ReactElement {
    const { t } = useLocale();
    const { theme, toggle } = useTheme();
    const label = theme === 'dark' ? t('nav.theme.toLight') : t('nav.theme.toDark');

    return (
        <button className="icon-button" type="button" onClick={toggle} aria-label={label} title={label}>
            <svg
                width="18"
                height="18"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.5"
                aria-hidden="true"
            >
                {theme === 'dark' ? (
                    <>
                        <circle cx="12" cy="12" r="4" />
                        <path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5" />
                    </>
                ) : (
                    <path d="M20.5 14A8.5 8.5 0 0 1 10 3.5 8.5 8.5 0 1 0 20.5 14Z" />
                )}
            </svg>
        </button>
    );
}

function LanguageSwitch(): React.ReactElement {
    const { t, locale, setLocale } = useLocale();

    return (
        <div className="lang-switch" role="group" aria-label={t('nav.language')}>
            {locales.map((option: Locale) => (
                <button
                    key={option}
                    type="button"
                    aria-pressed={locale === option}
                    onClick={() => setLocale(option)}
                    lang={option}
                    aria-label={t(option === 'en' ? 'nav.language.en' : 'nav.language.id')}
                    title={t(option === 'en' ? 'nav.language.en' : 'nav.language.id')}
                >
                    {localeNames[option]}
                </button>
            ))}
        </div>
    );
}

export function Shell({ children }: { children: React.ReactNode }): React.ReactElement {
    const { t } = useLocale();
    const { url } = usePage();

    return (
        <>
            <a className="skip-link" href="#main">
                {t('skip.link')}
            </a>
            <header className="nav container">
                <Brand as="link" />
                <div className="nav-right">
                    <nav className="nav-links" aria-label={t('nav.primaryLabel')}>
                        <a href="/#products">{t('nav.bots')}</a>
                        <a href="/#help">{t('nav.support')}</a>
                        <Link
                            className="nav-login"
                            href="/dashboard"
                            aria-current={url.split('?')[0] === '/dashboard' ? 'page' : undefined}
                        >
                            {t('nav.signIn')}
                            <Arrow diagonal />
                        </Link>
                    </nav>
                    <div className="nav-tools">
                        <LanguageSwitch />
                        <ThemeToggle />
                    </div>
                </div>
            </header>
            {children}
            <footer className="footer container">
                <div>
                    <Brand as="text" />
                    <p>{t('footer.blurb')}</p>
                </div>
                <nav className="footer-links" aria-label={t('footer.legalLabel')}>
                    <a href="/#help">{t('footer.helpLink')}</a>
                </nav>
                <small>{t('footer.copyright', { year: new Date().getFullYear() })}</small>
            </footer>
        </>
    );
}
