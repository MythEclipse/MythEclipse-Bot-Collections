import { Bullets, Section, Table } from './blocks';
import { contactEmail, type AppLegal } from './types';

const gmwUpdated = '2026-12-12';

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

const privacyBodyId = (
    <>
        <p>
            Kebijakan ini hanya berlaku untuk bot <strong>Nous (GMW — Guild Moderation Watcher)</strong> dalam
            MythEclipse Bot Collection. Bot lain memiliki kebijakan privasi sendiri. Dokumen ini menjelaskan data yang
            diproses saat bot dipasang di server, gateway intent yang diminta, penggunaan inferensi AI untuk moderasi,
            data yang disimpan, serta masa penyimpanan dan penghapusannya.
        </p>
        <Section title="Gateway intent Discord yang diminta">
            <p>
                Discord mengelompokkan akses ke event melalui intent. Nous (GMW) hanya meminta intent yang diperlukan
                untuk memoderasi pesan dan nama panggilan anggota di kanal non-NSFW yang dipantau.
            </p>
            <Table
                head={['Intent', 'Diminta', 'Kegunaan', 'Data yang disimpan']}
                rows={[
                    [
                        'Guilds (standar)',
                        'Ya',
                        'Membaca metadata server, kanal, thread, topik, penanda NSFW, dan role untuk menghormati pengecualian kanal, kanal NSFW, dan role staf yang dikecualikan.',
                        'ID server, ID kanal/thread, nama dan topik kanal, penanda NSFW, serta ID role.',
                    ],
                    [
                        'Guild Messages (standar)',
                        'Ya',
                        'Menerima event pembuatan, pengeditan, dan penghapusan pesan agar pesan yang diedit diperiksa ulang dan pesan yang dihapus dicatat dengan benar dalam log audit.',
                        'ID pesan, riwayat edit, waktu penghapusan, dan status moderasi.',
                    ],
                    [
                        'Message Content (privileged)',
                        'Ya',
                        'Membaca teks pesan, edit, embed, stiker, dan metadata lampiran di kanal non-NSFW yang dipantau untuk moderasi AI otomatis. Pemeriksaan mencakup ujaran kebencian/SARA, pelecehan, konten NSFW eksplisit, penipuan/phishing, promosi perjudian, serta upaya menghindari moderasi dengan memecah konten ke beberapa pesan pendek berurutan.',
                        'Isi pesan, riwayat edit, metadata lampiran, dan hasil moderasi AI.',
                    ],
                    [
                        'Server Members (privileged)',
                        'Ya',
                        'Membaca nama tampilan/nama panggilan dan ID role anggota untuk mendeteksi nama yang menyinggung, menghormati pengecualian role staf, dan mereset nama yang melanggar.',
                        'ID pengguna penulis, nama pengguna, salinan nama tampilan/nama panggilan, dan ID role dalam metadata pesan.',
                    ],
                    [
                        'Presence (privileged)',
                        'Tidak',
                        'Tidak diminta dan tidak diaktifkan. Bot tidak membaca status online, aktivitas, atau status kustom.',
                        'Tidak ada.',
                    ],
                ]}
            />
        </Section>
        <Section title="Data yang diproses">
            <Table
                head={['Data', 'Tujuan', 'Penyimpanan']}
                rows={[
                    [
                        'ID server, kanal, thread, dan pesan Discord',
                        'Membatasi aturan moderasi, pengecualian kanal, dan log audit sesuai server.',
                        'Disimpan di database PostgreSQL kami',
                    ],
                    [
                        'Isi pesan dan riwayat edit di kanal non-NSFW yang dipantau',
                        'Memeriksa kepatuhan terhadap aturan, mendeteksi pelanggaran yang dipecah ke beberapa pesan, dan menampilkan konteks moderasi kepada administrator server.',
                        'Disimpan dengan enkripsi AES-256-GCM, dengan masa penyimpanan bawaan 30 hari',
                    ],
                    [
                        'Metadata lampiran dan salinan arsip moderasi',
                        'Memeriksa gambar/stiker untuk konten NSFW, penipuan, atau kebencian serta menyimpan bukti jika pesan yang melanggar dihapus.',
                        'Disimpan dengan masa penyimpanan bawaan 30 hari',
                    ],
                    [
                        'ID pengguna penulis, nama pengguna, nama tampilan/nama panggilan, dan ID role',
                        'Mendeteksi nama yang menyinggung, menghormati pengecualian role staf, dan mencatat tindakan moderasi.',
                        'Disimpan di database kami',
                    ],
                    [
                        'Hasil moderasi AI, log tindakan, dan cache analisis gambar dengan kunci hash MD5 media',
                        'Mencatat tindakan delete_message / reset_nickname dan menghindari analisis ulang media yang sama.',
                        'Disimpan di database kami',
                    ],
                    [
                        'Status kehadiran, status suara, DM, email, kata sandi, dan profil pelacakan iklan',
                        'Tidak diperlukan oleh fitur bot.',
                        'Tidak dikumpulkan',
                    ],
                ]}
            />
        </Section>
        <Section title="Penggunaan data dan inferensi AI">
            <Bullets
                items={[
                    'Memeriksa pesan, edit, lampiran gambar non-NSFW, dan nama tampilan yang dicurigai berdasarkan aturan moderasi server.',
                    'Mendeteksi upaya menghindari moderasi melalui beberapa pesan, misalnya memecah kata terlarang ke pesan pendek berurutan dari penulis yang sama, lalu menghapus semua fragmen yang terlibat.',
                    'Menghapus pesan yang melanggar dan mereset nama panggilan yang menyinggung secara otomatis, dengan nama pengganti jika nama tampilan global juga menyinggung.',
                    'Menampilkan antrean moderasi, hasil pemeriksaan, dan statistik server di dashboard operator (https://gmw.asepharyana.my.id).',
                    'Teks pesan, deskripsi gambar non-NSFW, dan nama tampilan yang dicurigai dikirim ke endpoint inferensi LLM yang kompatibel dengan OpenAI dan diatur oleh operator, hanya untuk menghasilkan keputusan moderasi.',
                    'Hasil moderasi yang telah dianonimkan dan dibersihkan dari informasi pengenal pribadi, beserta contoh singkat pelanggaran aturan, dapat digunakan untuk melatih lebih lanjut pengklasifikasi moderasi konten internal kami yang bersifat privat. Tujuannya mengurangi kesalahan deteksi dan meningkatkan pengenalan bahasa gaul serta upaya penghindaran dalam bahasa Indonesia dan Inggris. Data tidak dijual, tidak dibagikan kepada pihak ketiga atau pengiklan, dan tidak digunakan untuk melatih model AI generatif publik atau serbaguna.',
                ]}
            />
        </Section>
        <Section title="Batasan penggunaan data">
            <Bullets
                items={[
                    'Kami tidak membaca DM, melacak status kehadiran/online, atau merekam audio suara.',
                    'Kami tidak menerapkan penghapusan otomatis di kanal bertanda NSFW atau kanal yang telah dikecualikan.',
                    'Kami tidak mereset nama panggilan anggota yang memiliki role staf yang telah dikecualikan.',
                    'Kami tidak menjual, menyewakan, atau membagikan data server kepada pengiklan maupun pialang data.',
                    'Kami tidak melatih model AI generatif publik atau serbaguna menggunakan pesan pengguna, dan tidak membagikan data ke kumpulan data pelatihan AI pihak ketiga.',
                    'Kami tidak menjalankan analitik pihak ketiga atau skrip pelacak di dashboard.',
                ]}
            />
        </Section>
        <Section title="Lokasi penyimpanan dan akses data">
            <p>
                Data disimpan di database PostgreSQL pada server yang kami operasikan. Arsip lampiran moderasi disimpan
                di penyimpanan yang dikendalikan operator. Token bot, kunci API LLM, dan kredensial database disimpan di
                Bitwarden Secrets Manager dan hanya dapat dibaca oleh akun layanan yang menjalankan bot. Akses ke host
                dibatasi untuk operator melalui kunci SSH.
            </p>
            <p>
                Isi pesan, riwayat edit, serta analisis/bukti moderasi dienkripsi sebelum ditulis ke PostgreSQL
                menggunakan <strong>AES-256-GCM</strong> dengan nonce acak 96-bit yang unik untuk setiap kolom. Kunci
                enkripsi 256-bit hanya disimpan di Bitwarden Secrets Manager, bukan di database atau kode sumber,
                sehingga dump database mentah tidak dapat dibaca tanpa kunci.
            </p>
        </Section>
        <Section title="Masa penyimpanan dan penghapusan">
            <Bullets
                items={[
                    <>
                        Pesan dan lampiran yang ditangkap dihapus otomatis setelah <strong>30 hari</strong> di
                        lingkungan produksi melalui tugas pembersihan terjadwal.
                    </>,
                    'Mengeluarkan bot dari server langsung menghentikan seluruh pengumpulan event untuk server tersebut.',
                    'Administrator server atau pengguna dapat meminta penghapusan data tersimpan untuk server atau ID penggunanya melalui email kontak di bawah.',
                ]}
            />
        </Section>
        <Section title="Anak-anak">
            <p>
                Bot ini tidak ditujukan untuk anak-anak. Discord mensyaratkan usia minimal 13 tahun, atau lebih tinggi
                jika diwajibkan hukum setempat. Kami tidak dengan sengaja menyimpan data pengguna di bawah usia
                tersebut.
            </p>
        </Section>
        <Section title="Perubahan kebijakan">
            <p>
                Halaman ini diperbarui ketika perilaku bot, intent, atau aturan penyimpanan berubah. Tanggal di bagian
                atas menunjukkan versi yang berlaku.
            </p>
        </Section>
        <Section title="Kontak">
            <p>
                Pertanyaan, permintaan penghapusan, atau laporan penyalahgunaan dapat dikirim ke{' '}
                <a href={'mailto:' + contactEmail}>{contactEmail}</a>. Lihat juga{' '}
                <a href="/apps/gmw/terms">ketentuan layanan Nous (GMW)</a>.
            </p>
        </Section>
    </>
);

const termsBodyId = (
    <>
        <p>
            Ketentuan ini berlaku untuk bot <strong>Nous (GMW — Guild Moderation Watcher)</strong> dalam MythEclipse Bot
            Collection dan dashboard-nya di <a href="https://gmw.asepharyana.my.id">gmw.asepharyana.my.id</a>. Dengan
            memasang bot atau menggunakan dashboard-nya, kamu menyetujui ketentuan ini. Jika tidak setuju, keluarkan bot
            dari servermu.
        </p>
        <Section title="Fungsi layanan">
            <p>
                Nous (GMW) menyediakan moderasi konten otomatis dengan bantuan AI untuk server Discord. Bot memantau
                kanal non-NSFW yang telah diatur, memeriksa pesan, edit, lampiran, serta nama panggilan, menghapus pesan
                yang melanggar termasuk pelanggaran yang dipecah ke beberapa pesan, mereset nama yang menyinggung, dan
                mencatat tindakan di dashboard moderasi server.
            </p>
        </Section>
        <Section title="Izin bot">
            <p>
                Bot meminta izin <strong>View Channels</strong>, <strong>Read Message History</strong>,{' '}
                <strong>Manage Messages</strong>, dan <strong>Manage Nicknames</strong> (nilai izin{' '}
                <code>134292480</code>). Bot tidak memerlukan <code>Administrator</code>. Agar reset nama panggilan
                berfungsi, role bot harus berada di atas role anggota biasa di Pengaturan Server → Role.
            </p>
        </Section>
        <Section title="Tanggung jawab administrator server">
            <p>
                Kamu harus memiliki wewenang untuk memasang bot dan mengatur aturan moderasi di servermu. Kamu
                bertanggung jawab memberi tahu anggota bahwa moderasi otomatis aktif, mengatur pengecualian kanal dan
                role staf dengan tepat, serta meninjau tindakan moderasi.
            </p>
        </Section>
        <Section title="Akurasi moderasi otomatis">
            <p>
                Moderasi berbasis AI dapat salah menandai konten yang tidak melanggar atau melewatkan konten yang
                melanggar. Moderator server tetap bertanggung jawab atas pengelolaan komunitas dan peninjauan
                penghapusan pesan atau reset nama panggilan otomatis.
            </p>
        </Section>
        <Section title="Aturan penggunaan">
            <Bullets
                items={[
                    'Jangan gunakan bot untuk melanggar Ketentuan Layanan atau Pedoman Komunitas Discord.',
                    'Jangan mencoba melewati batas permintaan, menyalahgunakan endpoint inferensi AI, atau menyelidiki dashboard tanpa izin.',
                    'Jangan gunakan bot untuk mengumpulkan pesan bagi pelatihan pihak ketiga yang tidak terkait atau untuk pengawasan.',
                ]}
            />
        </Section>
        <Section title="Ketersediaan dan penghentian">
            <p>
                Layanan disediakan apa adanya, tanpa jaminan, dan dapat berubah atau berhenti kapan saja. Kamu dapat
                berhenti menggunakan layanan dengan mengeluarkan bot dari server. Tindakan ini langsung menghentikan
                pengumpulan event sebagaimana dijelaskan dalam{' '}
                <a href="/apps/gmw/privacy">kebijakan privasi Nous (GMW)</a>.
            </p>
        </Section>
        <Section title="Kontak">
            <p>
                Pertanyaan tentang ketentuan ini dapat dikirim ke <a href={'mailto:' + contactEmail}>{contactEmail}</a>.
            </p>
        </Section>
    </>
);

export const gmwLegal: AppLegal = {
    slug: 'gmw',
    name: 'Nous (GMW)',
    summary: 'Automated AI moderation for messages and nicknames.',
    privacy: { updated: gmwUpdated, body: { en: privacyBody, id: privacyBodyId } },
    terms: { updated: gmwUpdated, body: { en: termsBody, id: termsBodyId } },
};
