import { Link } from '@inertiajs/react';
import * as React from 'react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import Lenis from 'lenis';
import { Arrow } from '../components/Arrow';
import { ProductCard } from '../components/ProductCard';
import { SeoHead } from '../components/SeoHead';
import { legalApps } from '../legal';
import { contactEmail } from '../legal/types';
import { useLocale } from '../lib/i18n';
import type { BotProduct } from '../lib/types';
import { Shell } from '../layouts/Shell';

gsap.registerPlugin(ScrollTrigger);

export default function Landing({ products }: { products: BotProduct[] }): React.ReactElement {
    const root = React.useRef<HTMLElement>(null);
    const { t, locale } = useLocale();

    React.useEffect(() => {
        const media = gsap.matchMedia();
        media.add('(prefers-reduced-motion: no-preference)', () => {
            const context = gsap.context(() => {
                gsap.timeline({ defaults: { ease: 'power3.out' } })
                    .from('.hero-title > span', { yPercent: 35, opacity: 0, stagger: 0.1, duration: 0.8 })
                    .from('.hero-intro', { opacity: 0, y: 16, duration: 0.5 }, '-=0.45')
                    .from('.role-preview', { rotate: 4, y: 35, opacity: 0, duration: 0.8 }, '-=0.65');
                gsap.to('.eclipse-disc', {
                    y: 65,
                    rotation: 25,
                    ease: 'none',
                    scrollTrigger: { trigger: '.hero', start: 'top top', end: 'bottom top', scrub: 1 },
                });
                gsap.utils.toArray<HTMLElement>('.product-card').forEach((row) => {
                    gsap.from(row, {
                        '--rule-scale': 0,
                        duration: 0.9,
                        ease: 'power2.inOut',
                        scrollTrigger: { trigger: row, start: 'top 90%', once: true },
                    });
                });
            }, root);
            const lenis = new Lenis({ anchors: true, smoothWheel: true });
            lenis.on('scroll', () => ScrollTrigger.update());
            const tick = (time: number) => lenis.raf(time * 1000);
            gsap.ticker.add(tick);
            return () => {
                gsap.ticker.remove(tick);
                lenis.destroy();
                context.revert();
            };
        });
        return () => media.revert();
    }, []);

    return (
        <Shell>
            <SeoHead title={t('landing.seo.title')} description={t('landing.seo.description')} path="/" />
            <main id="main" ref={root} lang={locale}>
                <section className="hero container">
                    <div className="hero-copy">
                        <p className="eyebrow">
                            <span className="signal-dot" />
                            {t('landing.eyebrow')}
                        </p>
                        <h1 className="hero-title">
                            <span>{t('landing.hero.line1')} </span>
                            <span>{t('landing.hero.line2')} </span>
                            <span className="accent-text">{t('landing.hero.line3')}</span>
                        </h1>
                        <div className="hero-intro">
                            <p className="hero-lead">{t('landing.hero.lead')}</p>
                            <div className="hero-actions">
                                <a className="button" href="#products">
                                    {t('landing.hero.secondary')}
                                    <Arrow />
                                </a>
                                <a className="text-link" href="#help">
                                    {t('landing.hero.cta')}
                                    <Arrow diagonal />
                                </a>
                            </div>
                        </div>
                    </div>
                    <div className="hero-stage">
                        <div className="eclipse-disc" aria-hidden="true">
                            <span />
                        </div>
                        <span className="stage-coordinate" aria-hidden="true">
                            ME / 01
                        </span>
                        <RolePreview />
                    </div>
                    <div className="hero-footnote">
                        <span>{t('landing.footnote')}</span>
                        <a href="#products">
                            {t('landing.scroll')}
                            <span aria-hidden="true">↓</span>
                        </a>
                    </div>
                </section>
                <section className="collection section container" id="products">
                    <div className="section-heading">
                        <p className="eyebrow">01 / {t('products.label')}</p>
                        <h2>{t('products.heading')}</h2>
                        <p>{t('products.body')}</p>
                    </div>
                    <div className="product-list">
                        {products.length === 0 && <p className="empty">{t('products.empty')}</p>}
                        {products.map((bot, index) => (
                            <ProductCard key={bot.id} bot={bot} index={index} />
                        ))}
                    </div>
                </section>
                <HelpSection />
                <section className="cta container">
                    <p className="eyebrow">03 / {t('cta.label')}</p>
                    <div className="cta-content">
                        <h2>
                            {t('cta.line1')}
                            <br />
                            <em>{t('cta.line2')}</em>
                        </h2>
                        <div>
                            <p>{t('cta.body')}</p>
                            <a className="button" href="#help">
                                {t('cta.button')}
                                <Arrow />
                            </a>
                        </div>
                    </div>
                </section>
            </main>
        </Shell>
    );
}

function RolePreview(): React.ReactElement {
    const { t } = useLocale();
    const [name, setName] = React.useState('Moonwalker');
    const [color, setColor] = React.useState('#c6f36b');
    const colors = [
        { value: '#c6f36b', label: t('preview.lime') },
        { value: '#9edcff', label: t('preview.blue') },
        { value: '#d7b8ff', label: t('preview.lilac') },
        { value: '#ffcba6', label: t('preview.peach') },
    ];

    return (
        <figure className="role-preview">
            <div className="preview-toolbar">
                <img className="pixel-art" src="/brand/badge-booster-role.png" alt="" width={24} height={24} />
                <span>Booster Role</span>
                <span className="preview-label">{t('preview.label')}</span>
            </div>
            <div className="preview-body">
                <p className="eyebrow">{t('preview.heading')}</p>
                <div className="member-preview">
                    <span className="member-avatar" aria-hidden="true">
                        m.
                    </span>
                    <div>
                        <strong>moonwalker</strong>
                        <output
                            className="role-chip"
                            style={{ '--role-color': color } as React.CSSProperties}
                            aria-live="polite"
                        >
                            <i />
                            {name.trim() || 'Moonwalker'}
                        </output>
                    </div>
                </div>
                <label className="preview-field">
                    {t('preview.name')}
                    <input
                        value={name}
                        maxLength={32}
                        onChange={(event) => setName(event.target.value)}
                        spellCheck={false}
                    />
                </label>
                <div className="preview-color-row">
                    <span id="role-color-label">{t('preview.color')}</span>
                    <div className="color-options" role="group" aria-labelledby="role-color-label">
                        {colors.map((option) => (
                            <button
                                key={option.value}
                                type="button"
                                style={{ backgroundColor: option.value }}
                                aria-label={option.label}
                                aria-pressed={color === option.value}
                                onClick={() => setColor(option.value)}
                            >
                                {color === option.value && <span aria-hidden="true">✓</span>}
                            </button>
                        ))}
                    </div>
                </div>
                <div className="preview-command">
                    <span aria-hidden="true">↳</span>
                    <code>/booster-role claim</code>
                </div>
                <p className="preview-safety">
                    <span aria-hidden="true">✓</span>
                    {t('proof.result')}
                </p>
            </div>
            <figcaption>{t('proof.caption')}</figcaption>
        </figure>
    );
}

function HelpSection(): React.ReactElement {
    const { t } = useLocale();
    return (
        <section className="help-band section container" id="help">
            <div className="help-intro">
                <p className="eyebrow">02 / {t('help.label')}</p>
                <h2>{t('help.heading')}</h2>
                <p>{t('help.body')}</p>
                <a className="contact-link" href={'mailto:' + contactEmail}>
                    {t('support.emailLabel')}
                    <Arrow diagonal />
                </a>
                <span className="contact-email">{contactEmail}</span>
            </div>
            <div className="help-content">
                <details className="support-disclosure">
                    <summary>
                        {t('support.h1')}
                        <span aria-hidden="true">+</span>
                    </summary>
                    <div>
                        <p>{t('support.body')}</p>
                        <ul className="help-list">
                            <li>{t('support.before.one')}</li>
                            <li>{t('support.before.two')}</li>
                            <li>{t('support.before.three')}</li>
                        </ul>
                    </div>
                </details>
                <div className="legal-directory">
                    {legalApps.map((app) => (
                        <article key={app.slug}>
                            <p className="eyebrow">{app.name}</p>
                            <Link href={'/apps/' + app.slug + '/privacy'}>
                                {t('legal.index.policy')}
                                <Arrow diagonal />
                            </Link>
                            <Link href={'/apps/' + app.slug + '/terms'}>
                                {t('legal.index.termsLink')}
                                <Arrow diagonal />
                            </Link>
                        </article>
                    ))}
                </div>
            </div>
        </section>
    );
}
