//! Product release version shared by SSR and hydration, embedded from the CI image tag source.
//! Changing runtime environment variables cannot relabel an already-built release.

const BUILD_VERSION: &str = include_str!("../VERSION");

pub fn current() -> &'static str {
    BUILD_VERSION.trim()
}

pub fn label() -> String {
    format!("v{}", current())
}
