use std::collections::{BTreeMap, BTreeSet};

use laravel::Application;
use laravel::testing::MakesConsoleRequests;
use serde::Deserialize;

use app::routes::catalog::{Surface, routes};

#[derive(Deserialize)]
struct MountedRoute {
    methods: Vec<String>,
    uri: String,
    handler: String,
}

fn normalize(methods: &[String]) -> String {
    let mut methods: Vec<String> = methods
        .iter()
        .filter(|method| method.as_str() != "HEAD")
        .map(|method| method.to_ascii_uppercase())
        .collect();
    methods.sort();
    methods.dedup();
    methods.join(",")
}

async fn mounted_routes(app: &Application) -> BTreeMap<(String, String), String> {
    let response = app.command("route:list --json").await;
    response.assert_successful();

    let mounted: Vec<MountedRoute> = serde_json::from_str(response.output()).unwrap();
    mounted
        .into_iter()
        .map(|route| ((normalize(&route.methods), route.uri), route.handler))
        .collect()
}

#[laravel::test]
async fn every_mounted_route_is_in_the_catalogue_and_nothing_else_is(app: Application) {
    let mounted = mounted_routes(&app).await;
    let catalogued: BTreeSet<(String, String)> = routes()
        .iter()
        .map(|entry| (entry.method.to_owned(), entry.path.to_owned()))
        .collect();
    let mounted_keys: BTreeSet<(String, String)> = mounted.keys().cloned().collect();

    let missing: Vec<_> = mounted_keys.difference(&catalogued).collect();
    assert!(
        missing.is_empty(),
        "routes mounted but missing from src/routes/catalog.rs: {missing:?}"
    );

    let phantom: Vec<_> = catalogued.difference(&mounted_keys).collect();
    assert!(
        phantom.is_empty(),
        "catalogue entries with no mounted route: {phantom:?}"
    );
}

#[laravel::test]
async fn the_catalogue_lists_each_route_once_with_its_mounted_handler(app: Application) {
    let mounted = mounted_routes(&app).await;

    let mut seen = BTreeSet::new();
    for entry in routes() {
        let key = (entry.method.to_owned(), entry.path.to_owned());
        assert!(seen.insert(key.clone()), "duplicate catalogue entry: {key:?}");
        assert!(!entry.notes.is_empty(), "catalogue entry without notes: {key:?}");

        let handler = mounted
            .get(&key)
            .unwrap_or_else(|| panic!("catalogue entry has no mounted route: {key:?}"));
        assert_eq!(
            &entry.handler, handler,
            "handler drifted for {key:?}; route:list reports {handler}"
        );
    }
}

#[test]
fn the_catalogue_separates_api_web_and_framework_surfaces() {
    for entry in routes() {
        match entry.surface {
            Surface::Api => assert!(
                entry.path.starts_with("/api/"),
                "api route outside /api: {}",
                entry.path
            ),
            Surface::Web => assert!(!entry.path.starts_with("/api/"), "web route under /api: {}", entry.path),
            Surface::Framework => assert!(
                entry.path.contains("fallback") || entry.path.starts_with("/_workflow/"),
                "unexpected framework route: {}",
                entry.path
            ),
        }
    }
}
