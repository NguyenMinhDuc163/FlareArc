//! Version stamp for static files that are not content-hashed by cargo-leptos (CSS, `/js`,
//! `/vendor`). The stamp is a hash of the file contents, so it changes exactly when a file changes.
//! Pages append it as `?v=<stamp>`: a new deploy renders new URLs, so neither the browser nor a CDN
//! can serve an old copy next to new HTML. The server computes it once at startup and writes it into
//! `<meta name="asset-ver">`; the browser reads that same value, so SSR and hydration agree.

#[cfg(feature = "ssr")]
fn compute() -> String {
    use std::hash::{Hash, Hasher};
    use std::path::{Path, PathBuf};
    fn walk(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                // `pkg` files already carry a content hash in their name.
                if p.strip_prefix(root).is_ok_and(|r| r == Path::new("pkg")) {
                    continue;
                }
                walk(&p, root, out);
            } else {
                out.push(p);
            }
        }
    }
    let root =
        PathBuf::from(std::env::var("LEPTOS_SITE_ROOT").unwrap_or_else(|_| "target/site".into()));
    let mut files = Vec::new();
    walk(&root, &root, &mut files);
    files.sort();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for f in files {
        f.strip_prefix(&root).unwrap_or(&f).hash(&mut h);
        if let Ok(b) = std::fs::read(&f) {
            b.hash(&mut h);
        }
    }
    format!("{:016x}", h.finish())
}

/// The stamp for this build. Same value on the server and in the browser.
pub fn asset_ver() -> String {
    #[cfg(feature = "ssr")]
    {
        static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        V.get_or_init(compute).clone()
    }
    #[cfg(not(feature = "ssr"))]
    {
        use leptos::prelude::document;
        document()
            .query_selector("meta[name=asset-ver]")
            .ok()
            .flatten()
            .and_then(|m| m.get_attribute("content"))
            .unwrap_or_default()
    }
}

/// `/app.css` becomes `/app.css?v=<stamp>`.
pub fn versioned(path: &str) -> String {
    format!("{path}?v={}", asset_ver())
}
