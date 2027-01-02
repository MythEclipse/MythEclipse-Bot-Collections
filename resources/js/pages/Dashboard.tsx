import { router } from '@inertiajs/react';
import * as React from 'react';
import { Arrow } from '../components/Arrow';
import { RoleDiagnostics, RoleSafety } from '../components/RoleSafety';
import { SeoHead } from '../components/SeoHead';
import { useLocale } from '../lib/i18n';
import type { MessageKey } from '../lib/i18n/en';
import type { GuildOverview, ManagedRoleReviews, SessionUser } from '../lib/types';
import { Shell } from '../layouts/Shell';

/** Set by the OAuth callback when it redirects back without a session. */
const authMessageKeys: Record<string, MessageKey> = {
    denied: 'dash.auth.denied',
    state: 'dash.auth.state',
    error: 'dash.auth.error',
};

type Props = {
    signedIn: boolean;
    user: SessionUser | null;
    auth: string | null;
    overview: GuildOverview | null;
    overviewError: string | null;
    roles: ManagedRoleReviews | null;
    rolesError: string | null;
    guildId: string | null;
};

export default function Dashboard({
    signedIn,
    user,
    auth,
    overview,
    overviewError,
    roles,
    rolesError,
}: Props): React.ReactElement {
    const { t } = useLocale();
    const reload = () => router.reload();

    return (
        <Shell>
            <SeoHead title={t('dash.seo.title')} description={t('dash.lead')} path="/dashboard" noindex />
            <main className="dashboard container" id="main">
                <div className="dashboard-top">
                    <div>
                        <p className="eyebrow">{t('dash.label')}</p>
                        <h1>{t('dash.h1')}</h1>
                        <p className="lead">{t('dash.lead')}</p>
                    </div>
                    {signedIn && user && <Avatar user={user} />}
                </div>

                {!signedIn && <SignIn notice={authNotice(auth, t)} />}

                {signedIn && user && (
                    <>
                        <SignedInBar user={user} />
                        {overviewError && (
                            <ErrorNote message={t('dash.loadError')} detail={overviewError} onRetry={reload} />
                        )}
                        {overview && <OverviewCard overview={overview} />}

                        {rolesError && (
                            <ErrorNote message={t('dash.rolesError')} detail={rolesError} onRetry={reload} />
                        )}
                        {roles && <RoleSafety reviews={roles} />}
                        {overview && <RoleDiagnostics guildId={overview.guildId} />}
                    </>
                )}
            </main>
        </Shell>
    );
}

function authNotice(flag: string | null, t: (key: MessageKey) => string): string | null {
    const key = flag ? authMessageKeys[flag] : undefined;
    return key ? t(key) : null;
}

function SignIn({ notice }: { notice: string | null }): React.ReactElement {
    const { t } = useLocale();

    return (
        <section className="admin-form">
            <div className="signin-main">
                <img className="pixel-art" src="/brand/badge-booster-role.png" alt="" width={56} height={56} />
                <h2>{t('dash.signIn.heading')}</h2>
                <p className="muted">{t('dash.signIn.body')}</p>
                {notice && (
                    <p className="form-error" role="alert">
                        {notice}
                    </p>
                )}
                <a className="button" href="/api/auth/discord">
                    {t('dash.signIn.button')}
                    <Arrow />
                </a>
                <p className="signin-note">{t('dash.signIn.note')}</p>
            </div>
            <aside className="signin-aside">
                <p className="eyebrow">{t('dash.signIn.access')}</p>
                <p>{t('dash.signIn.permissions')}</p>
                <ol className="signin-steps">
                    <li>{t('dash.signIn.step1')}</li>
                    <li>{t('dash.signIn.step2')}</li>
                    <li>{t('dash.signIn.step3')}</li>
                </ol>
            </aside>
        </section>
    );
}

function SignedInBar({ user }: { user: SessionUser }): React.ReactElement {
    const { t } = useLocale();
    const [pending, setPending] = React.useState(false);

    async function handleSignOut(): Promise<void> {
        setPending(true);
        await fetch('/api/auth/logout', { method: 'POST', credentials: 'include' });
        window.location.assign('/dashboard');
    }

    return (
        <div className="session-bar">
            <span>
                {t('dash.signedInAs')} <strong>{user.name}</strong>
            </span>
            <button className="text-link" type="button" onClick={() => void handleSignOut()} disabled={pending}>
                {pending ? t('dash.signingOut') : t('dash.signOut')}
            </button>
        </div>
    );
}

function Avatar({ user }: { user: SessionUser }): React.ReactElement {
    return (
        <span className="avatar" aria-hidden="true">
            {initials(user.name)}
        </span>
    );
}

function initials(name: string): string {
    const parts = name.trim().split(/\s+/).slice(0, 2);
    return parts.map((part) => part[0]?.toUpperCase() ?? '').join('') || 'ME';
}

function OverviewCard({ overview }: { overview: GuildOverview }): React.ReactElement {
    const { t, formatTime } = useLocale();

    return (
        <div className="metrics">
            <div className="dashboard-heading">
                <div>
                    <h2>{overview.name}</h2>
                    <p className="muted">{t('dash.guild', { id: overview.guildId })}</p>
                </div>
                <span className="status">{t('dash.connected')}</span>
            </div>
            <div className="metric-grid">
                <div className="metric">
                    <span>{t('metric.members')}</span>
                    <strong>{overview.memberCount.toLocaleString()}</strong>
                </div>
                <div className="metric">
                    <span>{t('metric.boosters')}</span>
                    <strong>{overview.boosterCount.toLocaleString()}</strong>
                </div>
                <div className="metric">
                    <span>{t('metric.managedRoles')}</span>
                    <strong>
                        {overview.managedRoleCount === null ? '—' : overview.managedRoleCount.toLocaleString()}
                    </strong>
                </div>
            </div>
            <p className="muted">{t('dash.readAt', { time: formatTime(overview.fetchedAt) })}</p>
        </div>
    );
}

function ErrorNote({
    message,
    detail,
    onRetry,
}: {
    message: string;
    detail: string;
    onRetry: () => void;
}): React.ReactElement {
    const { t } = useLocale();

    return (
        <div className="form-error error-note" role="alert">
            <p>{message}</p>
            <p className="error-detail">{detail}</p>
            <button className="text-link" type="button" onClick={onRetry}>
                {t('dash.retry')}
            </button>
        </div>
    );
}
