import { readFileSync, writeFileSync } from 'node:fs';

// Keeps Cargo.toml and Cargo.lock on the same version semantic-release picks.
// @semantic-release/npm already bumps package.json; the Rust manifests are
// bumped here in the prepare step so the binary version, the git tag and the
// image tag can never disagree.
const version = process.argv[2];

if (!version || !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(-[0-9A-Za-z.-]+)?$/.test(version)) {
    console.error(`usage: bump-version.mjs <semver version> (got: ${version ?? '<none>'})`);
    process.exit(1);
}

const toml = readFileSync('Cargo.toml', 'utf8');
const bumpedToml = toml.replace(/^version = "[^"]*"/m, `version = "${version}"`);

if (bumpedToml === toml && !toml.includes(`version = "${version}"`)) {
    console.error('Cargo.toml has no [package] version line to bump');
    process.exit(1);
}

writeFileSync('Cargo.toml', bumpedToml);

const lock = readFileSync('Cargo.lock', 'utf8');
const bumpedLock = lock.replace(
    /(\[\[package\]\]\nname = "mytheclipse-bot-collections"\nversion = ")[^"]*(")/,
    `$1${version}$2`,
);

if (bumpedLock === lock && !lock.includes(`version = "${version}"`)) {
    console.error('Cargo.lock has no entry for mytheclipse-bot-collections to bump');
    process.exit(1);
}

writeFileSync('Cargo.lock', bumpedLock);
console.log(`bumped Cargo.toml and Cargo.lock to ${version}`);
