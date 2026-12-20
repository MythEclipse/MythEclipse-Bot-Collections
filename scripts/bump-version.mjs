// Semver bump driven by the commits about to be pushed.
//
// The version is decided BEFORE the push, on the workstation, by this script in the
// lefthook `pre-push` hook: it rewrites every manifest, commits the bump and creates
// the `vX.Y.Z` tag locally. `.github/workflows/release.yml` only reacts to that tag
// and validates it against the manifests. Nothing derives a version in CI.
//
// That is the hook-driven shape used by the sibling repos (TeleUploader, 9router).
// The CI-owned semantic-release it replaces had two defects here:
//
//   1. It only ran on a push to main, so the version existed only inside a runner —
//      nothing on the workstation could say what the next release would be.
//   2. When a release run failed (the @semantic-release/npm ENOPKGNAME failure on the
//      migration merge, for one), the bump commit was already on main while the tag
//      and image were not, and the retry had to re-derive the version from the same
//      commit range.
//
// RULES, in precedence order:
//   1. a `BREAKING CHANGE:` footer or a `type!:` subject -> major
//   2. any `feat:` commit in the push range               -> minor
//   3. otherwise                                          -> patch
//
// That is the CONVENTIONAL mapping. This repo sits on the 1.x line and its tags
// follow feat->minor; copying 9router's "any feat: -> major" rule would publish
// 2.0.0 for the next feature commit and claim a compatibility break that never
// happened.
//
// Run manually (`npm run bump`) and by the lefthook pre-push hook. Safe to re-run:
// when HEAD already is the bump commit for this range and every manifest agrees,
// the script exits 0 instead of bumping a second time.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');

/** The commit message the bumped version must be committed under. */
const BUMP_SUBJECT = 'chore: adjust package.json version (bump)';
const BLOCK_PUSH_AFTER_BUMP = process.argv.includes('--block-push-after-bump');

/** The crate whose `[[package]]` entry in Cargo.lock carries the version. */
const CRATE_NAME = 'mytheclipse-bot-collections';

/** Run git, returning stdout, or "" when the command fails. */
function git(args) {
    try {
        return execFileSync('git', args, {
            cwd: projectRoot,
            encoding: 'utf8',
            stdio: ['ignore', 'pipe', 'ignore'],
        }).trim();
    } catch {
        return '';
    }
}

/** Resolve the remote-tracking ref this branch pushes to. */
function upstreamRef(branch) {
    const configured = git(['rev-parse', '--abbrev-ref', '--symbolic-full-name', `${branch}@{upstream}`]);
    if (configured) return configured;
    return `origin/${branch}`;
}

/** Full commit messages (subject + body) in the push range, oldest first. */
function pendingMessages(base, branch) {
    const range = base ? `${base}...${branch}` : branch;
    return git(['log', '--format=%B%x00', range])
        .split('\x00')
        .map((message) => message.trim())
        .filter(Boolean);
}

/** Subject lines of the commits in the push range, oldest first. */
function pendingSubjects(base, branch) {
    const range = base ? `${base}...${branch}` : branch;
    return git(['log', '--format=%s', range])
        .split('\n')
        .map((line) => line.trim())
        .filter(Boolean);
}

/** Repo-relative paths touched in the push range. */
function pendingFiles(base, branch) {
    const range = base ? `${base}...${branch}` : branch;
    return git(['diff', '--name-only', range])
        .split('\n')
        .map((line) => line.trim())
        .filter(Boolean);
}

/** Read a manifest by its repo-relative path. */
function readManifest(file) {
    return JSON.parse(readFileSync(resolve(projectRoot, file), 'utf8'));
}

/**
 * Every tracked manifest that carries a version, root first.
 *
 * `git ls-files` is the source rather than a glob: it lists tracked files only, so
 * node_modules and build output can never enter the sweep. Cargo.toml matters most:
 * `env!("CARGO_PKG_VERSION")` is what the binary reports, so a bump that skipped it
 * would ship a binary claiming the previous release. package-lock.json records the
 * root version twice and npm rewrites it on every install; leaving it out leaves the
 * tree dirty after the next `npm ci`.
 */
function versionedManifests() {
    const manifests = git(['ls-files'])
        .split('\n')
        .filter((file) => file === 'package.json' || file.endsWith('/package.json'))
        .filter((file) => typeof readManifest(file).version === 'string');

    if (git(['ls-files', 'Cargo.toml'])) manifests.push('Cargo.toml');
    if (git(['ls-files', 'package-lock.json'])) manifests.push('package-lock.json');
    return manifests.sort((a, b) => (a === 'package.json' ? -1 : b === 'package.json' ? 1 : a.localeCompare(b)));
}

/**
 * Validate a version write for a package.json and return the text it WOULD produce.
 *
 * Textual replacement rather than a JSON round-trip: the invariant that matters is
 * "the bump commit changes exactly one line per manifest", and that must hold for
 * whatever indentation the formatter chose. The result is parsed back to prove the
 * edit landed and moved one line only.
 */
function planVersionWrite(file, version) {
    const path = resolve(projectRoot, file);
    const original = readFileSync(path, 'utf8');
    const pkg = JSON.parse(original);
    if (pkg.version === version) return { file, changed: false, updated: original };

    // The FIRST `"version": "..."` in a package.json is the top-level one; a
    // dependency is always written `"pkg": "version"`, never as a `version` key.
    const updated = original.replace(/("version"\s*:\s*)"[^"]*"/, `$1"${version}"`);
    if (updated === original) {
        throw new Error(`${file} has a version field that could not be located textually`);
    }

    let parsed;
    try {
        parsed = JSON.parse(updated);
    } catch {
        throw new Error(`${file} would stop being valid JSON after the version edit`);
    }
    if (parsed.version !== version) {
        throw new Error(`${file}: expected the edit to set version ${version}, read back ${parsed.version}`);
    }

    const before = original.split('\n');
    const after = updated.split('\n');
    if (before.length !== after.length) {
        throw new Error(`${file}: the version edit changed the line count`);
    }
    const changed = before.filter((line, index) => line !== after[index]);
    if (changed.length !== 1) {
        throw new Error(`${file}: the version edit touched ${changed.length} lines, expected 1`);
    }

    return { file, changed: true, updated };
}

/** Plan a version write for Cargo.toml (the `[package]` version only). */
function planCargoVersionWrite(file, version) {
    const path = resolve(projectRoot, file);
    const original = readFileSync(path, 'utf8');

    const packageStart = original.indexOf('[package]');
    if (packageStart === -1) throw new Error(`${file} has no [package] section`);

    const before = original.slice(0, packageStart);
    const section = original.slice(packageStart);
    const match = section.match(/^(version\s*=\s*)"([^"]*)"/m);
    if (!match) throw new Error(`${file} has no version field in [package]`);
    if (match[2] === version) return { file, changed: false, updated: original };

    const replaced = section.replace(/^(version\s*=\s*)"[^"]*"/m, `$1"${version}"`);
    const updated = before + replaced;
    if (updated === original) {
        throw new Error(`${file} has a version field that could not be located textually`);
    }

    const beforeLines = original.split('\n');
    const afterLines = updated.split('\n');
    if (beforeLines.length !== afterLines.length) {
        throw new Error(`${file}: the version edit changed the line count`);
    }
    const changed = beforeLines.filter((line, index) => line !== afterLines[index]);
    if (changed.length !== 1) {
        throw new Error(`${file}: the version edit touched ${changed.length} lines, expected 1`);
    }

    return { file, changed: true, updated };
}

/** Plan a version write for package-lock.json (the root package's two occurrences). */
function planLockVersionWrite(file, version) {
    const path = resolve(projectRoot, file);
    const original = readFileSync(path, 'utf8');
    if (JSON.parse(original).version === version) return { file, changed: false, updated: original };

    // Two occurrences belong to the root package: the top-level `"version"` and the
    // one under `"packages": { "": { ... } }`. A dependency's version is written
    // `"pkg": "x.y.z"`, and a nested package's entry is keyed by path, so replacing
    // the first two occurrences is exact.
    let seen = 0;
    const updated = original.replace(/("version"\s*:\s*)"[^"]*"/g, (match, prefix) => {
        seen += 1;
        return seen <= 2 ? `${prefix}"${version}"` : match;
    });

    const parsed = JSON.parse(updated);
    if (parsed.version !== version) {
        throw new Error(`${file}: expected the edit to set version ${version}, read back ${parsed.version}`);
    }
    if (parsed.packages?.['']?.version !== version) {
        throw new Error(`${file}: the root package entry still reads ${parsed.packages?.['']?.version}`);
    }

    const before = original.split('\n');
    const after = updated.split('\n');
    if (before.length !== after.length) throw new Error(`${file}: the version edit changed the line count`);
    const changed = before.filter((line, index) => line !== after[index]);
    if (changed.length !== 2) {
        throw new Error(`${file}: the version edit touched ${changed.length} lines, expected 2`);
    }

    return { file, changed: true, updated };
}

/** Plan a write for whichever manifest kind a path names. */
function planWrite(file, version) {
    if (file === 'Cargo.toml') return planCargoVersionWrite(file, version);
    if (file === 'package-lock.json') return planLockVersionWrite(file, version);
    return planVersionWrite(file, version);
}

/** The version a manifest currently declares, or `null` when it cannot be read. */
function manifestVersion(file) {
    try {
        if (file === 'Cargo.toml') {
            const text = readFileSync(resolve(projectRoot, file), 'utf8');
            const section = text.slice(text.indexOf('[package]'));
            return section.match(/^(version\s*=\s*)"([^"]*)"/m)?.[2] ?? null;
        }
        if (file === 'Cargo.lock') {
            const text = readFileSync(resolve(projectRoot, file), 'utf8');
            const entry = text.split('[[package]]').find((block) => block.includes(`name = "${CRATE_NAME}"`));
            return entry?.match(/^version = "([^"]*)"/m)?.[1] ?? null;
        }
        return JSON.parse(readFileSync(resolve(projectRoot, file), 'utf8')).version ?? null;
    } catch {
        return null;
    }
}

/**
 * Refuse to bump from drifted manifests: every manifest must agree with
 * package.json BEFORE anything is written, or the bump builds on a version no
 * release ever published.
 */
function assertManifestsAgree(manifests) {
    const current = readManifest('package.json').version;
    const drifted = manifests
        .map((file) => ({ file, version: manifestVersion(file) }))
        .filter(({ version }) => version !== current);
    const lock = manifestVersion('Cargo.lock');
    if (lock !== current) drifted.push({ file: 'Cargo.lock', version: lock });

    if (drifted.length > 0) {
        for (const { file, version } of drifted) {
            console.error(`[bump] ${file} is on ${version ?? '<unreadable>'} but package.json is on ${current}`);
        }
        console.error(
            `[bump] Refusing to bump from drifted manifests. Bring them to ${current} (run \`node scripts/bump-version.mjs --sync\` once, or set the version by hand), commit, then bump.`,
        );
        process.exit(1);
    }
}

/** Decide the bump kind from the push range. */
function bumpKind(messages) {
    // A `BREAKING CHANGE:` / `BREAKING-CHANGE:` footer, or a `type!:` subject. The
    // footer is matched anywhere in the body; the `!` only in the subject position
    // so a `!` inside prose cannot trigger a major release.
    if (messages.some((message) => /(^|\n)BREAKING[ -]CHANGE:/.test(message))) return 'major';
    if (messages.some((message) => /^[a-z]+(\([^)]*\))?!:/.test(message.split('\n')[0] ?? ''))) return 'major';
    if (messages.some((message) => /^feat(\([^)]*\))?:/.test(message.split('\n')[0] ?? ''))) return 'minor';
    return 'patch';
}

function nextVersion(current, kind) {
    const [major, minor, patch] = current.split('.').map(Number);
    if ([major, minor, patch].some((part) => Number.isNaN(part))) {
        throw new Error(`Unparsable version in package.json: ${current}`);
    }
    if (kind === 'major') return `${major + 1}.0.0`;
    if (kind === 'minor') return `${major}.${minor + 1}.0`;
    return `${major}.${minor}.${patch + 1}`;
}

/**
 * True when HEAD already is the bump commit for this range AND every manifest
 * carries the current version.
 *
 * The message-and-file check alone is not enough: a bump commit that skipped a
 * manifest leaves that manifest on the previous version while HEAD still looks like
 * a completed bump, so the next push skips and the drift survives. A manifest that
 * disagrees with package.json means the bump is incomplete and owes another one.
 */
function bumpAlreadyApplied(manifests) {
    if (git(['log', '-1', '--format=%s', 'HEAD']) !== BUMP_SUBJECT) return false;

    // Files the HEAD commit itself touched (no second revision: comparing HEAD to a
    // branch name that IS HEAD yields an empty diff and the check passes vacuously).
    const touched = git(['diff-tree', '--no-commit-id', '--name-only', '-r', 'HEAD'])
        .split('\n')
        .map((line) => line.trim())
        .filter(Boolean);
    const allowed = new Set([...manifests, 'Cargo.lock']);
    if (touched.length === 0 || !touched.every((file) => allowed.has(file))) return false;

    const current = readManifest('package.json').version;
    if (!manifests.every((file) => manifestVersion(file) === current)) return false;
    return manifestVersion('Cargo.lock') === current;
}

function main() {
    const manifests = versionedManifests();
    const current = readManifest('package.json').version;

    // The script stages and commits every manifest, so an unrelated edit already in
    // the tree would ride along in the bump commit and hide the one number the commit
    // was supposed to change. Refuse rather than commit someone else's work.
    const dirty = git(['status', '--porcelain', '--untracked-files=no']).split('\n').filter(Boolean);
    if (dirty.length > 0) {
        console.error('[bump] Working tree has uncommitted changes — commit them first:');
        for (const line of dirty) console.error(`[bump]   ${line}`);
        process.exit(1);
    }

    const branch = git(['rev-parse', '--abbrev-ref', 'HEAD']);
    if (!branch || branch === 'HEAD') {
        console.error('[bump] Detached HEAD — cannot determine what is being pushed. Skipping.');
        process.exit(0);
    }

    // An explicit `--base <ref>` names the range instead of the branch's upstream. The
    // manual pre-merge step for a PR branch needs it: the branch is already pushed, so
    // the upstream range is empty, while the PR's range against main still carries the
    // feat/breaking commits that decide the bump.
    const baseFlag = process.argv.indexOf('--base');
    const explicitBase = baseFlag !== -1 ? (process.argv[baseFlag + 1] ?? '') : '';
    const base = explicitBase || upstreamRef(branch);
    if (!git(['rev-parse', '--verify', '--quiet', base])) {
        if (explicitBase) {
            console.error(`[bump] --base ${explicitBase} is not a known revision.`);
            process.exit(1);
        }
        // The branch has never been pushed. There is no range to compare against, so
        // any bump here would be guessed from the entire history. Nothing to do.
        console.log(`[bump] No upstream ${base} yet - first push of this branch. Skipping.`);
        return;
    }

    const messages = pendingMessages(base, branch);
    const subjects = pendingSubjects(base, branch);
    const files = pendingFiles(base, branch);
    const kind = bumpKind(messages);

    // Nothing pending means nothing to bump: an empty range must not invent a version.
    // (`bumpKind([])` would answer "patch", which is why this guard comes first.)
    if (messages.length === 0) {
        console.log(`[bump] Nothing pending between ${base} and ${branch}. No bump.`);
        return;
    }

    // Re-bumping an already-bumped range would skip a release number, and the
    // pre-push hook always runs after the bump commit was made.
    if (bumpAlreadyApplied(manifests)) {
        console.log(
            `[bump] HEAD is already the bump commit for this range (${subjects.length} pending commit(s), ${files.length} changed file(s) vs ${base}). No change.`,
        );
        return;
    }

    // The recovery path (`--sync`): bring every manifest to package.json's version
    // without changing that version. Used when drift is detected.
    if (process.argv.includes('--sync')) {
        const planned = manifests.map((file) => planWrite(file, current));
        for (const entry of planned) if (entry.changed) writeFileSync(resolve(projectRoot, entry.file), entry.updated);
        console.log(
            `[bump] Synced ${planned.filter((entry) => entry.changed).length} manifest(s) to ${current}. Commit them.`,
        );
        return;
    }

    assertManifestsAgree(manifests);

    const target = nextVersion(current, kind);

    // PLAN ALL WRITES BEFORE MAKING ANY OF THEM: a manifest that failed validation
    // must not leave the ones before it rewritten on disk.
    const planned = manifests.map((file) => planWrite(file, target));
    const written = planned.filter((entry) => entry.changed).map((entry) => entry.file);
    for (const entry of planned) {
        if (entry.changed) writeFileSync(resolve(projectRoot, entry.file), entry.updated);
    }

    // REFRESH Cargo.lock IN THE SAME COMMIT. Cargo.lock records the crate's own
    // version in its `[[package]] name = "mytheclipse-bot-collections"` entry.
    // Editing Cargo.toml without it leaves the lock describing the previous release,
    // and `cargo build --locked` then fails with "cannot update the lock file because
    // --locked was passed to prevent this".
    if (written.includes('Cargo.toml')) {
        const lockPath = resolve(projectRoot, 'Cargo.lock');
        if (existsSync(lockPath)) {
            const lockBefore = readFileSync(lockPath, 'utf8');
            try {
                execFileSync('cargo', ['update', '--workspace', '--offline'], {
                    cwd: projectRoot,
                    stdio: ['ignore', 'ignore', 'inherit'],
                });
            } catch {
                // --offline fails when the registry cache is cold. Retry with the
                // network: a stale lockfile is worse than a fetch.
                execFileSync('cargo', ['update', '--workspace'], {
                    cwd: projectRoot,
                    stdio: ['ignore', 'ignore', 'inherit'],
                });
            }
            const lockAfter = readFileSync(lockPath, 'utf8');
            if (lockAfter !== lockBefore) {
                // Prove the only change is our own version. A dependency moved by
                // accident is a supply-chain change smuggled into a version bump.
                const before = lockBefore.split('\n');
                const after = lockAfter.split('\n');
                if (before.length !== after.length) {
                    throw new Error('Cargo.lock changed shape, not just the crate version');
                }
                const changedIndexes = before
                    .map((line, index) => (line !== after[index] ? index : -1))
                    .filter((index) => index !== -1);
                const landed = changedIndexes.map((index) => after[index].trim());
                const expectedLine = `version = "${target}"`;
                if (landed.length !== 1 || landed[0] !== expectedLine) {
                    throw new Error(
                        `Cargo.lock changed ${landed.length} line(s) (${JSON.stringify(landed)}); expected exactly one, ${JSON.stringify(expectedLine)}`,
                    );
                }
                written.push('Cargo.lock');
                console.log('[bump]   Cargo.lock (crate version only)');
            }
        }
    }

    const manifestWrites = written.filter((file) => manifests.includes(file));
    console.log(`[bump] ${current} -> ${target} (${kind}) — ${manifestWrites.length}/${manifests.length} manifest(s)`);
    for (const file of written) console.log(`[bump]   ${file}`);
    console.log(`[bump] ${subjects.length} pending commit(s), ${files.length} changed file(s) vs ${base}`);
    for (const subject of subjects) console.log(`[bump]   - ${subject}`);

    // Commit it here rather than printing an instruction. The hook runs on pre-push:
    // the push is already in flight, so a version left in the working tree ships as
    // the OLD number and stays behind as dirt that the next push bumps again from
    // the stale base.
    execFileSync('git', ['add', ...new Set([...manifests, ...written])], {
        cwd: projectRoot,
        stdio: ['ignore', 'ignore', 'inherit'],
    });
    execFileSync('git', ['commit', '-m', BUMP_SUBJECT, '--no-verify'], {
        cwd: projectRoot,
        stdio: ['ignore', 'ignore', 'inherit'],
    });
    console.log(`[bump] Committed ${target} as "${BUMP_SUBJECT}".`);

    // Tag the bump commit locally: release.yml is tag-triggered, so without a tag
    // there is nothing for it to build. Annotated (`git describe` needs the tag
    // object), idempotent (a re-run after a stopped push must not fail because the
    // tag it just created is still there).
    if (!git(['rev-parse', '--verify', '--quiet', `refs/tags/v${target}`])) {
        execFileSync('git', ['tag', '-a', `v${target}`, '-m', `v${target}`], {
            cwd: projectRoot,
            stdio: ['ignore', 'ignore', 'inherit'],
        });
        console.log(`[bump] Tagged v${target}. Push it with \`git push --follow-tags\` to publish.`);
    }

    if (BLOCK_PUSH_AFTER_BUMP) {
        console.error(
            '[bump] Version bump committed. Push stopped once so the bump commit is included on the next push.',
        );
        process.exitCode = 1;
    }
}

main();
