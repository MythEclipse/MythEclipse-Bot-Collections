import { Bullets, Section, Table } from './blocks';
import { contactEmail, type AppLegal } from './types';

const gmwUpdated = 'December 12, 2026';

const privacyBody = (
    <>
        <p>
            This policy covers the <strong>Nous (GMW — Guild Moderation Watcher)</strong> bot from the MythEclipse Bot
            Collection, and only that bot. Other bots in the collection have their own privacy policy. It explains what
            the Discord application processes when installed in a server, which gateway intents it requests, how AI
            moderation inference is used, what is stored, and how data is retained or deleted.
        </p>

        <Section title="Discord gateway intents we request">
            <p>
                Discord groups event access into intents. Nous (GMW) requests only the intents required to moderate
                messages and member nicknames in monitored non-NSFW channels.
            </p>
            <Table
                head={['Intent', 'Requested', 'What it is used for', 'What we store from it']}
                rows={[
                    [
                        'Guilds (standard)',
                        'Yes',
                        'Reading server, channel, thread, topic, NSFW flag, and role metadata so excluded channels, NSFW channels, and staff exempt roles are respected.',
                        'Guild id, channel/thread id, channel name/topic, NSFW flag, and role ids.',
                    ],
                    [
                        'Guild Messages (standard)',
                        'Yes',
                        'Receiving message create, edit, and delete events so edited messages are re-evaluated and deleted messages are marked accurately in the audit log.',
                        'Message id, edit history, deletion timestamp, and moderation status.',
                    ],
                    [
                        'Message Content (privileged)',
                        'Yes',
                        'Reading message text, edits, embeds, stickers, and attachment metadata in monitored non-NSFW channels for automated AI moderation (detecting hate speech/SARA, harassment, explicit NSFW, scams/phishing, gambling promotions, and split-message evasion across consecutive short messages).',
                        'Message content, edit history, attachment metadata, and AI moderation verdicts.',
                    ],
                    [
                        'Server Members (privileged)',
                        'Yes',
                        'Reading member display names/nicknames and role ids to detect offensive nicknames, enforce staff exempt-role boundaries, and reset violating nicknames.',
                        'Author user id, username, display name/nickname snapshot, and role ids in message metadata.',
                    ],
                    [
                        'Presence (privileged)',
                        'No',
                        'Not requested and not enabled. The bot never reads online status, activity, or custom status.',
                        'Nothing.',
                    ],
                ]}
            />
        </Section>

        <Section title="Data we process">
            <Table
                head={['Data', 'Why', 'Stored']}
                rows={[
                    [
                        'Discord guild, channel, thread, and message ids',
                        'To scope moderation rules, channel exclusions, and audit logs per server.',
                        'Yes, in our PostgreSQL database',
                    ],
                    [
                        'Message content and edit history (monitored non-NSFW channels)',
                        'To evaluate rule compliance, catch split-message bypasses, and show moderation context to server admins.',
                        'Yes, encrypted at rest (AES-256-GCM), 30-day retention by default',
                    ],
                    [
                        'Attachment metadata and moderation archive copies',
                        'To inspect images/stickers for NSFW/scam/hate content and preserve evidence if a violating message is deleted.',
                        'Yes, 30-day retention by default',
                    ],
                    [
                        'Author user id, username, display name/nickname, and role ids',
                        'To detect offensive nicknames, respect exempt staff roles, and record moderation actions.',
                        'Yes, in our database',
                    ],
                    [
                        'AI moderation verdicts, action logs, and vision cache (keyed by media MD5 hash)',
                        'To record delete_message / reset_nickname actions and avoid re-analyzing identical media.',
                        'Yes, in our database',
                    ],
                    [
                        'Presence, voice state, DMs, emails, passwords, ad-tracking profiles',
                        'Not needed for any feature.',
                        'Never collected',
                    ],
                ]}
            />
        </Section>

        <Section title="How we use the data and AI inference">
            <Bullets
                items={[
                    'Evaluate messages, edits, non-NSFW image attachments, and suspect display names against server moderation rules.',
                    'Detect multi-message / split-message bypasses (e.g., splitting a prohibited word across consecutive short messages by the same author) and remove all participating fragments.',
                    'Automatically delete violating messages and reset offensive nicknames (with fallback replacement if the global display name is also offensive).',
                    'Display moderation queues, verdicts, and server statistics on the operator dashboard (https://gmw.asepharyana.my.id).',
                    'Message text, non-NSFW image descriptions, and suspect display names are sent to an operator-configured OpenAI-compatible LLM inference endpoint solely to produce moderation verdicts.',
                    'Anonymized, PII-scrubbed moderation verdicts and short rule-violation examples may be used to fine-tune our private, internal content-moderation classifier to reduce false positives and improve Indonesian/English slang and evasion detection. Data is never sold, never shared with third parties or advertisers, and never used to train public or general-purpose generative AI models.',
                ]}
            />
        </Section>

        <Section title="What we never do">
            <Bullets
                items={[
                    'We do not read DMs, track presence/online status, or record voice audio.',
                    'We do not enforce auto-delete in NSFW-marked channels or configured excluded channels.',
                    'We do not reset nicknames of members holding configured exempt staff roles.',
                    'We do not sell, rent, or share server data with advertisers or data brokers.',
                    'We do not train public or general-purpose generative AI models on user messages, and we never share data with third-party AI training datasets.',
                    'We do not run third-party analytics or tracking scripts on the dashboard.',
                ]}
            />
        </Section>

        <Section title="Where the data lives and who can reach it">
            <p>
                Records live in a PostgreSQL database on a server we operate, and archived moderation attachments are
                stored on operator-controlled storage. Bot tokens, LLM API keys, and database credentials are held in
                Bitwarden Secrets Manager and readable only by the service accounts that run the bot. Host access is
                limited to the operator over SSH keys.
            </p>
            <p>
                Stored message content, edit history, and moderation analysis/evidence are encrypted at rest before
                being written to PostgreSQL using <strong>AES-256-GCM</strong> with a unique random 96-bit nonce per
                field. The 256-bit encryption key is stored exclusively in Bitwarden Secrets Manager (never in the
                database or source code), so raw database dumps cannot be read without the key.
            </p>
        </Section>

        <Section title="Retention and deletion">
            <Bullets
                items={[
                    <>
                        Captured messages and attachments are automatically purged after <strong>30 days</strong> in
                        production by the scheduled retention cleanup job.
                    </>,
                    'Removing the bot from a server stops all event collection for that server immediately.',
                    'A server administrator or user can request deletion of stored records for their server or user id by writing to the contact email below.',
                ]}
            />
        </Section>

        <Section title="Children">
            <p>
                This bot is not directed at children. Discord requires users to be at least 13 years old, or older where
                local law says so, and we do not knowingly keep data about anyone below that age.
            </p>
        </Section>

        <Section title="Changes to this policy">
            <p>
                We update this page when the bot&apos;s behaviour, intents, or retention rules change. The date at the
                top always reflects the current version.
            </p>
        </Section>

        <Section title="Contact">
            <p>
                Questions, deletion requests, or abuse reports: <a href={`mailto:${contactEmail}`}>{contactEmail}</a>.
                See also the <a href="/apps/gmw/terms">Nous (GMW) terms of service</a>.
            </p>
        </Section>
    </>
);

const termsBody = (
    <>
        <p>
            These terms cover the <strong>Nous (GMW — Guild Moderation Watcher)</strong> bot from the MythEclipse Bot
            Collection, and its dashboard at <a href="https://gmw.asepharyana.my.id">gmw.asepharyana.my.id</a>. By
            installing the bot or using its dashboard, you agree to them. If you do not agree, remove the bot from your
            server.
        </p>

        <Section title="What the service does">
            <p>
                Nous (GMW) provides automated AI-assisted content moderation for Discord servers. It monitors configured
                non-NSFW channels, evaluates messages, edits, attachments, and nicknames, automatically deletes
                violating messages (including split-message bypasses), resets offensive nicknames, and logs actions to
                the server moderation dashboard.
            </p>
        </Section>

        <Section title="Bot permissions">
            <p>
                The bot requests <strong>View Channels</strong>, <strong>Read Message History</strong>,{' '}
                <strong>Manage Messages</strong>, and <strong>Manage Nicknames</strong> (permission integer{' '}
                <code>134292480</code>). It does not require <code>Administrator</code>. For nickname resets to work,
                the bot&apos;s own role must sit above regular member roles in Server Settings → Roles.
            </p>
        </Section>

        <Section title="Server administrator responsibility">
            <p>
                You must have authority to install bots and configure moderation rules in your server. You are
                responsible for informing your server members that automated moderation is active, configuring excluded
                channels and exempt staff roles appropriately, and reviewing moderation actions.
            </p>
        </Section>

        <Section title="Automated moderation accuracy">
            <p>
                AI-based moderation can produce false positives or false negatives. Server moderators remain responsible
                for final community governance and for reviewing any automated deletions or nickname resets.
            </p>
        </Section>

        <Section title="Acceptable use">
            <Bullets
                items={[
                    'Do not use the bot to violate Discord Terms of Service or Community Guidelines.',
                    'Do not attempt to bypass rate limits, abuse the AI inference endpoint, or probe the dashboard.',
                    'Do not use the bot to harvest messages for unrelated third-party training or surveillance.',
                ]}
            />
        </Section>

        <Section title="Availability and termination">
            <p>
                The service is provided as-is, without warranty, and may change or stop at any time. You can stop using
                the service at any time by removing the bot from your server, which immediately stops event collection
                as described in the <a href="/apps/gmw/privacy">Nous (GMW) privacy policy</a>.
            </p>
        </Section>

        <Section title="Contact">
            <p>
                Questions about these terms: <a href={`mailto:${contactEmail}`}>{contactEmail}</a>.
            </p>
        </Section>
    </>
);

export const gmwLegal: AppLegal = {
    slug: 'gmw',
    name: 'Nous (GMW)',
    summary: 'Automated AI moderation for messages and nicknames.',
    privacy: { updated: gmwUpdated, body: privacyBody },
    terms: { updated: gmwUpdated, body: termsBody },
};
