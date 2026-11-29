use crate::api::get_session;
use crate::components::*;
use crate::model::*;
use crate::pages;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::components::{Outlet, ParentRoute, Route, Router, Routes, A};
use leptos_router::path;

const INIT_SCRIPT: &str = "(function(){try{var d=document.documentElement,t=localStorage.getItem('flarearc.theme');if(t==='light'||t==='dark')d.setAttribute('data-theme',t);d.classList.add('m-enter');setTimeout(function(){d.classList.add('m-enter-done')},700)}catch(e){}})()";

pub fn shell(options: LeptosOptions) -> impl IntoView {
    let nonce = leptos::nonce::use_nonce();
    let n = nonce.as_ref().map(|n| n.to_string()).unwrap_or_default();
    let csp = format!("default-src 'self'; script-src 'self' 'wasm-unsafe-eval' 'nonce-{n}'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' ws: wss:; worker-src 'self' blob:; object-src 'none'; base-uri 'self'");
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
                <meta http-equiv="Content-Security-Policy" content=csp/>
                <meta name="theme-color" content="#18191b"/>
                <meta name="color-scheme" content="dark light"/>
                <link rel="icon" href="/favicon.svg" type="image/svg+xml"/>
                <script nonce=n.clone()>{INIT_SCRIPT}</script>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet id="app-css" href="/app.css"/>
        <Stylesheet id="xterm-css" href="/vendor/xterm.css"/>
        <Title text="FlareArc: Connect. Control. Simplify."/>
        <Router>
            <Routes fallback=|| view! { <NotFound/> }>
                <Route path=path!("/login") view=pages::login::LoginPage/>
                <ParentRoute path=path!("") view=Shell>
                    <Route path=path!("/") view=pages::overview::OverviewPage/>
                    <Route path=path!("/tunnels") view=pages::tunnels::TunnelsPage/>
                    <Route path=path!("/applications") view=pages::applications::ApplicationsPage/>
                    <Route path=path!("/policies") view=pages::policies::PoliciesPage/>
                    <Route path=path!("/dns") view=pages::dns::DnsPage/>
                    <Route path=path!("/rules") view=pages::rules::RulesPage/>
                    <Route path=path!("/deploy") view=pages::deploy::DeployPage/>
                    <Route path=path!("/ssh") view=pages::ssh::SshPage/>
                    <Route path=path!("/settings") view=pages::settings::SettingsPage/>
                </ParentRoute>
            </Routes>
        </Router>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <main class="login" style="justify-content:center;align-items:flex-start;padding:var(--s-8)">
            <EmptyState icon="search" title="Page not found" body="That address does not exist in FlareArc.">
                <a class="btn btn--primary" href="/">"Back to overview"</a>
            </EmptyState>
        </main>
    }
}

#[component]
fn Splash() -> impl IntoView {
    view! { <div class="login" role="status" aria-label="Loading"><SkeletonRows n=4/></div> }
}

/// Signed-in frame. Loads the session once; every page below reads it from context.
#[component]
fn Shell() -> impl IntoView {
    let session = Resource::new(|| (), |_| get_session());
    view! {
        <Title text="FlareArc"/>
        <Suspense fallback=|| view! { <Splash/> }>
            {move || session.get().map(|r| match r {
                Ok(info) => view! { <Dashboard info/> }.into_any(),
                Err(AppError::Unauthenticated) => {
                    navigate("/login?e=expired");
                    view! { <Splash/> }.into_any()
                }
                Err(e) => view! { <main class="page"><ErrorState err=e/></main> }.into_any(),
            })}
        </Suspense>
    }
}

#[component]
fn Dashboard(info: SessionInfo) -> impl IntoView {
    let app = AppCtx::new(info);
    provide_context(app.clone());
    let menu = RwSignal::new(false);
    let theme = RwSignal::new(String::from("dark"));
    let offline = RwSignal::new(false);

    // Client-only: restore the last account (if still granted), the theme, and watch the network.
    {
        let app = app.clone();
        Effect::new(move |_| {
            if let Some(saved) = local_get("flarearc.account") {
                if app.accounts.iter().any(|a| a.id == saved) {
                    app.account.set(saved);
                }
            }
            theme.set(current_theme());
        });
    }
    let off = window_event_listener(leptos::ev::offline, move |_| offline.set(true));
    let on = window_event_listener(leptos::ev::online, move |_| offline.set(false));
    on_cleanup(move || {
        off.remove();
        on.remove();
    });

    let csrf = app.csrf.clone();
    let accounts = app.accounts.clone();
    let account = app.account;
    let close = move |_| menu.set(false);
    view! {
        <a class="skip-link" href="#main">"Skip to content"</a>
        <Show when=move || offline.get()><div class="offline" role="alert">"You are offline. Changes will not save until the connection returns."</div></Show>
        <div class="app">
            <aside class="rail" data-open=move || menu.get().to_string() aria-label="Primary">
                <div class="brand"><Mark/><span>"Flare"<b>"Arc"</b></span></div>
                <div class="acct">
                    <label class="sr-only" for="acct-select">"Cloudflare account"</label>
                    <select id="acct-select" class="select" prop:value=move || account.get() on:change=move |e| { let v = event_target_value(&e); local_set("flarearc.account", &v); account.set(v); }>
                        {accounts.into_iter().map(|a| { let id = a.id.clone(); let sel = id.clone(); view! { <option value=id selected=move || account.get() == sel>{a.name}</option> } }).collect_view()}
                    </select>
                </div>
                <nav class="nav" on:click=close>
                    <A href="/" exact=true><Icon name="overview"/>"Overview"</A>
                    <div class="nav__label">"Connect"</div>
                    <A href="/tunnels"><Icon name="tunnel"/>"Tunnels"</A>
                    <A href="/deploy"><Icon name="rocket"/>"Quick Deploy"</A>
                    <A href="/ssh"><Icon name="terminal"/>"SSH"</A>
                    <div class="nav__label">"Protect"</div>
                    <A href="/applications"><Icon name="shield"/>"Applications"</A>
                    <A href="/policies"><Icon name="policy"/>"Policies"</A>
                    <div class="nav__label">"Zones"</div>
                    <A href="/dns"><Icon name="globe"/>"DNS"</A>
                    <A href="/rules"><Icon name="redirect"/>"Rules"</A>
                    <div class="nav__label">"Account"</div>
                    <A href="/settings"><Icon name="settings"/>"Settings"</A>
                </nav>
                <div class="rail__foot">
                    <button class="btn btn--ghost" type="button" aria-label="Toggle light and dark theme" on:click=move |_| {
                        let next = if theme.get_untracked() == "light" { "dark" } else { "light" };
                        set_theme(next);
                        theme.set(next.to_string());
                    }>
                        {move || if theme.get() == "light" { view! { <Icon name="moon"/> }.into_any() } else { view! { <Icon name="sun"/> }.into_any() }}
                        {move || if theme.get() == "light" { "Dark" } else { "Light" }}
                    </button>
                    <form method="post" action="/auth/logout">
                        <input type="hidden" name="csrf" value=csrf/>
                        <button class="btn btn--ghost" type="submit"><Icon name="logout"/>"Disconnect"</button>
                    </form>
                </div>
            </aside>
            <Show when=move || menu.get()><div class="scrim scrim--rail" on:click=close></div></Show>
            <div class="main">
                <div class="topbar">
                    <button class="btn btn--icon" aria-label="Open menu" aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|m| *m = !*m)><Icon name="menu"/></button>
                    <div class="brand"><Mark/><span>"Flare"<b>"Arc"</b></span></div>
                    <span style="width:36px"></span>
                </div>
                <main id="main" class="page" tabindex="-1">
                    <Outlet/>
                </main>
            </div>
        </div>
        <Toasts/>
    }
}
