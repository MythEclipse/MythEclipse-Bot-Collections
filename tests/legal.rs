//! Guards the binding legal text the Discord applications point at.
//!
//! The documents are React components (`resources/js/legal/*.tsx`) so the server
//! never renders them; these assertions read the source files directly. They are
//! snapshots of the things a Discord reviewer or a member relies on: which
//! documents exist, their slugs, their section headings, their dates and the
//! contact address.

use std::fs;

fn source(path: &str) -> String {
    fs::read_to_string(format!("{}/resources/js/legal/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn assert_contains(haystack: &str, needle: &str, file: &str) {
    assert!(haystack.contains(needle), "{file} no longer contains: {needle}");
}

#[test]
fn the_legal_registry_lists_both_bots_and_the_shared_contact_and_date() {
    let index = source("index.ts");
    let types = source("types.ts");

    assert_contains(
        &index,
        "export const legalApps: AppLegal[] = [boosterRoleLegal, gmwLegal];",
        "legal/index.ts",
    );
    assert_contains(
        &index,
        "return legalApps.find((app) => app.slug === slug);",
        "legal/index.ts",
    );
    assert_contains(
        &types,
        "export const contactEmail = 'superaseph@gmail.com';",
        "legal/types.ts",
    );
    assert_contains(
        &types,
        "export const lastUpdated = 'November 1, 2026';",
        "legal/types.ts",
    );
}

#[test]
fn booster_role_privacy_keeps_its_sections_slug_and_date() {
    let file = source("booster-role.tsx");

    for heading in [
        "Discord gateway intents we request",
        "Data we process",
        "How we use the data",
        "What we never do",
        "Where the data lives and who can reach it",
        "Retention and deletion",
        "Children",
        "Changes to this policy",
        "Contact",
    ] {
        assert_contains(&file, &format!("title=\"{heading}\""), "booster-role.tsx");
    }
    assert_contains(&file, "slug: 'booster-role'", "booster-role.tsx");
    assert_contains(&file, "name: 'Booster Role'", "booster-role.tsx");
    assert_contains(
        &file,
        "privacy: { updated: lastUpdated, body: privacyBody }",
        "booster-role.tsx",
    );
    assert_contains(
        &file,
        "terms: { updated: lastUpdated, body: termsBody }",
        "booster-role.tsx",
    );
    assert_contains(&file, "AES-256-GCM", "booster-role.tsx");
}

#[test]
fn booster_role_terms_keep_their_sections() {
    let file = source("booster-role.tsx");

    for heading in [
        "What the service does",
        "Bot permissions",
        "Server administrator responsibility",
        "Acceptable use",
        "Availability and termination",
        "Contact",
    ] {
        assert_contains(&file, &format!("title=\"{heading}\""), "booster-role.tsx");
    }
}

#[test]
fn gmw_privacy_keeps_its_sections_slug_date_and_moderation_disclosure() {
    let file = source("gmw.tsx");

    for heading in [
        "Discord gateway intents we request",
        "Data we process",
        "How we use the data and AI inference",
        "What we never do",
        "Where the data lives and who can reach it",
        "Retention and deletion",
        "Children",
        "Changes to this policy",
        "Contact",
    ] {
        assert_contains(&file, &format!("title=\"{heading}\""), "gmw.tsx");
    }
    assert_contains(&file, "slug: 'gmw'", "gmw.tsx");
    assert_contains(&file, "const gmwUpdated = 'December 12, 2026';", "gmw.tsx");
    assert_contains(&file, "AES-256-GCM", "gmw.tsx");
    assert_contains(
        &file,
        "fine-tune our private, internal content-moderation classifier",
        "gmw.tsx",
    );
    assert_contains(&file, "privacy: { updated: gmwUpdated, body: privacyBody }", "gmw.tsx");
    assert_contains(&file, "terms: { updated: gmwUpdated, body: termsBody }", "gmw.tsx");
}

#[test]
fn gmw_terms_keep_their_sections_including_moderation_accuracy() {
    let file = source("gmw.tsx");

    for heading in [
        "What the service does",
        "Bot permissions",
        "Server administrator responsibility",
        "Automated moderation accuracy",
        "Acceptable use",
        "Availability and termination",
        "Contact",
    ] {
        assert_contains(&file, &format!("title=\"{heading}\""), "gmw.tsx");
    }
}

#[test]
fn both_documents_point_at_the_shared_contact_address() {
    for file in ["booster-role.tsx", "gmw.tsx"] {
        let text = source(file);
        assert_contains(&text, "import { contactEmail", file);
        assert_contains(&text, "mailto:${contactEmail}", file);
    }
}
