import { Bullets, Section, Table } from './blocks';
import { contactEmail, lastUpdated, type AppLegal } from './types';

const privacyBody = (
    <>
        <p>
            This policy covers the <strong>Booster Role</strong> bot from the MythEclipse Bot Collection, and only that
            bot. Other bots in the collection have their own privacy policy. It explains exactly what the Discord
            application processes when it is installed in a server, which gateway intents it requests, what it stores,
            and how to have that data deleted.
        </p>

        <Section title="Discord gateway intents we request">
            <p>
                Discord groups event access into intents. Booster Role requests the two intents it needs to keep booster
                roles correct, and no others. The privileged intents marked as not requested are deliberately disabled
                in the application settings; enabling one would require a policy change first.
            </p>
            <Table
                head={['Intent', 'Requested', 'What it is used for', 'What we store from it']}
                rows={[
                    [
                        'Guilds (standard)',
                        'Yes',
                        'Receiving slash commands, and reading server, channel, and role metadata (role names, colours, positions, permissions) so a cosmetic role can be created, renamed, recoloured, or deleted.',
                        'Role id, role name, role colours, role icon, and the guild id of the server that owns the record.',
                    ],
                    [
                        'Server Members (privileged)',
                        'Yes',
                        'Receiving member join, leave, and role-change events. This is how the bot knows a member gained or lost the configured booster eligibility role, so a custom role is offered, or removed, at the right moment.',
                        'The Discord user id of the booster, the guild id, and the role id the bot created for them.',
                    ],
                    [
                        'Presence (privileged)',
                        'No',
                        'Not requested and not enabled. The bot never reads online status, activity, or custom status.',
                        'Nothing.',
                    ],
                    [
                        'Message Content (privileged)',
                        'No',
                        'Not requested and not enabled. The bot works only through slash commands, which Discord delivers as interactions with their own payload; it never reads the message stream.',
                        'Nothing.',
                    ],
                ]}
            />
        </Section>

        <Section title="Data we process">
            <Table
                head={['Data', 'Why', 'Stored']}
                rows={[
                    ['Discord guild (server) id', "To keep each server's data separate.", 'Yes, in our database'],
                    [
                        'Discord user id of the booster',
                        'To prove the custom role belongs to that member.',
                        'Yes, encrypted at rest',
                    ],
                    [
                        'Discord role id',
                        'To rename, recolour, or delete only the role the bot created.',
                        'Yes, in our database',
                    ],
                    [
                        'Role customisation: name, primary colour, secondary colour, icon image',
                        'To apply your choices to the role. An uploaded icon is sent to Discord as the role icon, and a copy is kept with the record so it can be restored.',
                        'Yes, in our database',
                    ],
                    [
                        'Timestamps (created / updated)',
                        'To keep records consistent and to clean up roles that no longer apply.',
                        'Yes, in our database',
                    ],
                    [
                        'Message content, other attachments, presence, activity, voice state, email, IP-based profiles',
                        'Not needed for any feature.',
                        'Never collected',
                    ],
                ]}
            />
        </Section>

        <Section title="How we use the data">
            <Bullets
                items={[
                    'Create, rename, recolour, and delete the cosmetic role a booster asked for.',
                    'Decide whether a member is currently eligible for a custom role.',
                    'Remove a role automatically when the member stops boosting, or when it would otherwise become unsafe.',
                    'Reply inside Discord, for example a boost greeting in the configured channel.',
                    'Diagnose errors and abuse. We do not build profiles, advertise, or sell anything.',
                ]}
            />
        </Section>

        <Section title="What we never do">
            <Bullets
                items={[
                    'We do not read, log, or store the content of your messages.',
                    'We do not track presence, activity, or who is online.',
                    'We do not sell, rent, or share data with advertisers or data brokers.',
                    'We do not use third-party analytics or tracking scripts on this website.',
                    'We do not grant the bot Administrator, and it never touches roles it did not create.',
                ]}
            />
        </Section>

        <Section title="Where the data lives and who can reach it">
            <p>
                Records live in a PostgreSQL database on a server we operate. The bot token and database credentials are
                held in a secrets manager and readable only by the service accounts that run the bot. Host access is
                limited to the operator over SSH keys. Discord itself processes the events and API calls needed to run
                the features above, under its own privacy policy.
            </p>
            <p>
                The Discord user id of each booster is encrypted before it is written, with AES-256-GCM, so the stored
                value cannot be read from the database, a backup, or a dump without the key. Every record is sealed with
                its own random initialisation vector and bound to its server id, so a value copied from one server
                cannot be replayed into another. The key lives in the secrets manager, not in the database and not in
                the source code. Lookups use a separate keyed hash rather than the id itself, so the plaintext id is
                never part of a query.
            </p>
        </Section>

        <Section title="Retention and deletion">
            <Bullets
                items={[
                    <>
                        A member can delete their role and its record at any time with <code>/booster-role delete</code>
                        .
                    </>,
                    'When a member stops boosting, the custom role and its record are deleted automatically.',
                    <>
                        A record is kept for at most <strong>29 days</strong>, after which it and its role are deleted
                        automatically even if the member is still boosting; the member may claim a fresh role at any
                        time.
                    </>,
                    <>
                        <code>/booster-role mydata</code> shows you exactly what is stored about you, and
                        <code>/booster-role privacy</code> repeats this summary inside Discord.
                    </>,
                    'A server administrator can ask for every record belonging to their server to be deleted by writing to the address below; we delete them and confirm.',
                    'Removing the bot from a server stops all processing for that server immediately.',
                    'We keep limited security records where the law requires it, and nothing else.',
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
                We update this page when the bot's behaviour changes, for example if a new intent were ever needed. The
                date at the top always reflects the current version, and material changes are announced in the servers
                that use the bot before they take effect.
            </p>
        </Section>

        <Section title="Contact">
            <p>
                Questions, deletion requests, or abuse reports: <a href={`mailto:${contactEmail}`}>{contactEmail}</a>.
                See also the <a href="/apps/booster-role/terms">Booster Role terms of service</a>.
            </p>
        </Section>
    </>
);

const termsBody = (
    <>
        <p>
            These terms cover the <strong>Booster Role</strong> bot from the MythEclipse Bot Collection, and only that
            bot. By installing it or using its dashboard, you agree to them. If you do not agree, remove the bot from
            your server.
        </p>

        <Section title="What the service does">
            <p>
                Booster Role gives members who boost a Discord server a cosmetic role they can name, colour, and add an
                icon to. The role is created by the bot, carries no permissions, and is removed when the member stops
                being eligible.
            </p>
        </Section>

        <Section title="Bot permissions">
            <p>
                The bot asks for <strong>Manage Roles</strong> and nothing more. It creates and edits only roles it
                created itself, keeps them below the configured staff anchor role, and refuses to grant moderation,
                administrative, channel, or integration permissions to any role it manages. You are responsible for
                keeping the bot's own role above the cosmetic roles it manages.
            </p>
        </Section>

        <Section title="Server administrator responsibility">
            <p>
                You must have authority to install bots and configure the server. You are responsible for reviewing role
                positions, permissions, and which administrators have access to your workspace.
            </p>
        </Section>

        <Section title="Acceptable use">
            <Bullets
                items={[
                    'Do not use the bot to abuse Discord, evade moderation, or interfere with another server.',
                    'Do not attempt to make the bot grant permissions, edit roles it does not own, or exceed its purpose.',
                    'Do not use role names or icons to distribute harmful, hateful, or illegal content.',
                ]}
            />
        </Section>

        <Section title="Availability and termination">
            <p>
                The service is provided as-is, without warranty, and may change or stop at any time. We may remove
                access from a server that breaks these terms. You can stop using the service at any time by removing the
                bot, which also stops all processing described in the{' '}
                <a href="/apps/booster-role/privacy">Booster Role privacy policy</a>.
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
            Kebijakan ini hanya berlaku untuk bot <strong>Booster Role</strong> dalam MythEclipse Bot Collection. Bot
            lain memiliki kebijakan privasi sendiri. Dokumen ini menjelaskan data yang diproses saat bot dipasang di
            server, gateway intent yang diminta, data yang disimpan, dan cara meminta penghapusannya.
        </p>
        <Section title="Gateway intent Discord yang diminta">
            <p>
                Discord mengelompokkan akses ke event melalui intent. Booster Role hanya meminta dua intent yang
                diperlukan untuk mengelola role booster. Privileged intent yang tidak diminta dinonaktifkan di
                pengaturan aplikasi. Pengaktifannya memerlukan perubahan kebijakan terlebih dahulu.
            </p>
            <Table
                head={['Intent', 'Diminta', 'Kegunaan', 'Data yang disimpan']}
                rows={[
                    [
                        'Guilds (standar)',
                        'Ya',
                        'Menerima slash command dan membaca metadata server, kanal, serta role (nama, warna, posisi, dan izin) untuk membuat, mengganti nama, mengubah warna, atau menghapus role kosmetik.',
                        'ID role, nama role, warna role, ikon role, dan ID server pemilik data.',
                    ],
                    [
                        'Server Members (privileged)',
                        'Ya',
                        'Menerima event anggota bergabung, keluar, dan perubahan role. Bot menggunakan event ini untuk mengetahui apakah anggota memperoleh atau kehilangan role syarat booster, lalu menawarkan atau menghapus role khususnya.',
                        'ID pengguna Discord milik booster, ID server, dan ID role yang dibuat untuknya.',
                    ],
                    [
                        'Presence (privileged)',
                        'Tidak',
                        'Tidak diminta dan tidak diaktifkan. Bot tidak membaca status online, aktivitas, atau status kustom.',
                        'Tidak ada.',
                    ],
                    [
                        'Message Content (privileged)',
                        'Tidak',
                        'Tidak diminta dan tidak diaktifkan. Bot hanya menggunakan slash command yang dikirim Discord sebagai interaksi dengan payload tersendiri, tanpa membaca aliran pesan.',
                        'Tidak ada.',
                    ],
                ]}
            />
        </Section>
        <Section title="Data yang diproses">
            <Table
                head={['Data', 'Tujuan', 'Penyimpanan']}
                rows={[
                    ['ID guild (server) Discord', 'Memisahkan data tiap server.', 'Disimpan di database kami'],
                    [
                        'ID pengguna Discord milik booster',
                        'Memastikan role khusus dimiliki anggota tersebut.',
                        'Disimpan dengan enkripsi saat tersimpan',
                    ],
                    [
                        'ID role Discord',
                        'Mengganti nama, mengubah warna, atau menghapus hanya role yang dibuat bot.',
                        'Disimpan di database kami',
                    ],
                    [
                        'Kustomisasi role: nama, warna utama, warna kedua, dan gambar ikon',
                        'Menerapkan pilihan pengguna ke role. Ikon yang diunggah dikirim ke Discord sebagai ikon role. Salinannya disimpan bersama data role agar dapat dipulihkan.',
                        'Disimpan di database kami',
                    ],
                    [
                        'Waktu pembuatan dan pembaruan',
                        'Menjaga konsistensi data dan membersihkan role yang sudah tidak berlaku.',
                        'Disimpan di database kami',
                    ],
                    [
                        'Isi pesan, lampiran lain, status kehadiran, aktivitas, status suara, email, dan profil berbasis IP',
                        'Tidak diperlukan oleh fitur bot.',
                        'Tidak dikumpulkan',
                    ],
                ]}
            />
        </Section>
        <Section title="Penggunaan data">
            <Bullets
                items={[
                    'Membuat, mengganti nama, mengubah warna, dan menghapus role kosmetik yang diminta booster.',
                    'Menentukan apakah anggota masih memenuhi syarat untuk mendapatkan role khusus.',
                    'Menghapus role secara otomatis ketika anggota berhenti melakukan boost atau role tidak lagi aman.',
                    'Mengirim balasan di Discord, misalnya sapaan boost di kanal yang telah diatur.',
                    'Mendiagnosis error dan penyalahgunaan. Kami tidak membuat profil pengguna, memasang iklan, atau menjual apa pun.',
                ]}
            />
        </Section>
        <Section title="Batasan penggunaan data">
            <Bullets
                items={[
                    'Kami tidak membaca, mencatat, atau menyimpan isi pesan pengguna.',
                    'Kami tidak melacak status kehadiran, aktivitas, atau siapa yang sedang online.',
                    'Kami tidak menjual, menyewakan, atau membagikan data kepada pengiklan maupun pialang data.',
                    'Kami tidak menggunakan analitik pihak ketiga atau skrip pelacak di situs ini.',
                    'Bot tidak diberi izin Administrator dan tidak menyentuh role yang tidak dibuatnya.',
                ]}
            />
        </Section>
        <Section title="Lokasi penyimpanan dan akses data">
            <p>
                Data disimpan di database PostgreSQL pada server yang kami operasikan. Token bot dan kredensial database
                disimpan di pengelola rahasia dan hanya dapat dibaca oleh akun layanan yang menjalankan bot. Akses ke
                host dibatasi untuk operator melalui kunci SSH. Discord memproses event dan panggilan API yang
                diperlukan untuk fitur di atas berdasarkan kebijakan privasinya sendiri.
            </p>
            <p>
                ID pengguna Discord setiap booster dienkripsi dengan AES-256-GCM sebelum disimpan. Nilainya tidak dapat
                dibaca dari database, cadangan, atau dump tanpa kunci. Setiap data menggunakan vektor inisialisasi acak
                tersendiri dan diikat ke ID server, sehingga nilai yang disalin dari satu server tidak dapat digunakan
                ulang di server lain. Kunci disimpan di pengelola rahasia, bukan di database atau kode sumber. Pencarian
                menggunakan hash berkunci terpisah sehingga ID dalam bentuk teks asli tidak menjadi bagian dari kueri.
            </p>
        </Section>
        <Section title="Masa penyimpanan dan penghapusan">
            <Bullets
                items={[
                    <>
                        Anggota dapat menghapus role dan data terkait kapan saja melalui{' '}
                        <code>/booster-role delete</code>.
                    </>,
                    'Ketika anggota berhenti melakukan boost, role khusus dan datanya dihapus secara otomatis.',
                    <>
                        Data disimpan paling lama <strong>29 hari</strong>. Setelah itu, data dan role dihapus otomatis
                        meskipun anggota masih melakukan boost. Anggota dapat mengambil role baru kapan saja.
                    </>,
                    <>
                        <code>/booster-role mydata</code> menampilkan data yang disimpan tentang pengguna.{' '}
                        <code>/booster-role privacy</code> menampilkan ringkasan ini di Discord.
                    </>,
                    'Administrator server dapat meminta penghapusan semua data servernya melalui email di bawah. Kami akan menghapus data tersebut dan mengirim konfirmasi.',
                    'Mengeluarkan bot dari server langsung menghentikan seluruh pemrosesan untuk server tersebut.',
                    'Kami hanya menyimpan catatan keamanan terbatas jika diwajibkan hukum.',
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
                Halaman ini diperbarui ketika perilaku bot berubah, misalnya jika diperlukan intent baru. Tanggal di
                bagian atas menunjukkan versi yang berlaku. Perubahan penting diumumkan di server yang menggunakan bot
                sebelum diberlakukan.
            </p>
        </Section>
        <Section title="Kontak">
            <p>
                Pertanyaan, permintaan penghapusan, atau laporan penyalahgunaan dapat dikirim ke{' '}
                <a href={'mailto:' + contactEmail}>{contactEmail}</a>. Lihat juga{' '}
                <a href="/apps/booster-role/terms">ketentuan layanan Booster Role</a>.
            </p>
        </Section>
    </>
);

const termsBodyId = (
    <>
        <p>
            Ketentuan ini hanya berlaku untuk bot <strong>Booster Role</strong> dalam MythEclipse Bot Collection. Dengan
            memasang bot atau menggunakan dashboard-nya, kamu menyetujui ketentuan ini. Jika tidak setuju, keluarkan bot
            dari servermu.
        </p>
        <Section title="Fungsi layanan">
            <p>
                Booster Role memberi anggota yang melakukan boost pada server Discord sebuah role kosmetik yang nama,
                warna, dan ikonnya dapat mereka pilih. Role dibuat oleh bot, tidak memiliki izin, dan dihapus ketika
                anggota tidak lagi memenuhi syarat.
            </p>
        </Section>
        <Section title="Izin bot">
            <p>
                Bot hanya meminta izin <strong>Manage Roles</strong>. Bot hanya membuat dan mengedit role yang dibuatnya
                sendiri, menempatkannya di bawah role staf yang telah diatur sebagai batas, serta menolak pemberian izin
                moderasi, administrasi, kanal, atau integrasi kepada role yang dikelolanya. Kamu bertanggung jawab
                memastikan posisi role bot berada di atas role kosmetik yang dikelolanya.
            </p>
        </Section>
        <Section title="Tanggung jawab administrator server">
            <p>
                Kamu harus memiliki wewenang untuk memasang bot dan mengatur server. Kamu bertanggung jawab meninjau
                posisi role, izin, dan administrator yang dapat mengakses dashboard servermu.
            </p>
        </Section>
        <Section title="Aturan penggunaan">
            <Bullets
                items={[
                    'Jangan gunakan bot untuk menyalahgunakan Discord, menghindari moderasi, atau mengganggu server lain.',
                    'Jangan mencoba membuat bot memberikan izin, mengedit role yang bukan miliknya, atau bekerja di luar fungsinya.',
                    'Jangan menggunakan nama atau ikon role untuk menyebarkan konten berbahaya, penuh kebencian, atau melanggar hukum.',
                ]}
            />
        </Section>
        <Section title="Ketersediaan dan penghentian">
            <p>
                Layanan disediakan apa adanya, tanpa jaminan, dan dapat berubah atau berhenti kapan saja. Kami dapat
                mencabut akses server yang melanggar ketentuan ini. Kamu dapat berhenti menggunakan layanan dengan
                mengeluarkan bot. Tindakan ini juga menghentikan seluruh pemrosesan yang dijelaskan dalam{' '}
                <a href="/apps/booster-role/privacy">kebijakan privasi Booster Role</a>.
            </p>
        </Section>
        <Section title="Kontak">
            <p>
                Pertanyaan tentang ketentuan ini dapat dikirim ke <a href={'mailto:' + contactEmail}>{contactEmail}</a>.
            </p>
        </Section>
    </>
);

export const boosterRoleLegal: AppLegal = {
    slug: 'booster-role',
    name: 'Booster Role',
    summary: 'Cosmetic roles that respect your server.',
    privacy: { updated: lastUpdated, body: { en: privacyBody, id: privacyBodyId } },
    terms: { updated: lastUpdated, body: { en: termsBody, id: termsBodyId } },
};
