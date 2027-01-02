import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

type Manifest = {
    overrides: Record<string, string>;
};

type Lockfile = {
    packages: Record<string, { version?: string }>;
};

const readJson = <T>(relativePath: string): T =>
    JSON.parse(readFileSync(fileURLToPath(new URL(relativePath, import.meta.url)), 'utf8')) as T;

const manifest = readJson<Manifest>('../../../package.json');
const lockfile = readJson<Lockfile>('../../../package-lock.json');

// GHSA-p9q2-3w37-w9wr is patched in 11.0.25; 11.0.31 is the pinned baseline
// that also carries the subsequent glob correctness fixes.
const PATCHED_MINIMATCH = '11.0.25';
const PINNED_MINIMATCH = '11.0.31';

const compareVersions = (left: string, right: string) => {
    const a = left.split('.').map(Number);
    const b = right.split('.').map(Number);
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
        const diff = (a[i] ?? 0) - (b[i] ?? 0);
        if (diff !== 0) return diff;
    }
    return 0;
};

describe('dependency overrides', () => {
    it('pins minimatch to a patched version without downgrading the baseline', () => {
        const override = manifest.overrides.minimatch ?? '';

        expect(compareVersions(override, PATCHED_MINIMATCH)).toBeGreaterThanOrEqual(0);
        expect(compareVersions(override, PINNED_MINIMATCH)).toBeGreaterThanOrEqual(0);
    });

    it('keeps every locked minimatch resolution patched and in sync with the override', () => {
        const override = manifest.overrides.minimatch ?? '';
        const resolutions = Object.entries(lockfile.packages)
            .filter(([path]) => path.split('/').at(-1) === 'minimatch')
            .map(([path, entry]) => ({ path, version: entry.version ?? '' }));

        expect(resolutions.length).toBeGreaterThan(0);
        for (const { path, version } of resolutions) {
            expect(compareVersions(version, PATCHED_MINIMATCH), path).toBeGreaterThanOrEqual(0);
            expect(compareVersions(version, PINNED_MINIMATCH), path).toBeGreaterThanOrEqual(0);
            expect(version, `${path} must match the package.json override`).toBe(override);
        }
    });
});
