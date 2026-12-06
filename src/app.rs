use crate::api::get_session;
use crate::components::*;
use crate::i18n::{initial_lang, provide_i18n, t, ts};
use crate::model::*;
use crate::pages;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Meta, MetaTags, Title};
use leptos_router::components::{Outlet, ParentRoute, Route, Router, Routes, A};
use leptos_router::path;

const INIT_SCRIPT: &str = concat!(
    // Theme + enter animation (runs before first paint)
    "(function(){try{var d=document.documentElement,t=localStorage.getItem('flarearc.theme');",
    "if(t==='light'||t==='dark')d.setAttribute('data-theme',t);",
    "d.classList.add('m-enter');setTimeout(function(){d.classList.add('m-enter-done')},700)",
    "}catch(e){}})();",
    // Page-tooltip smart positioning: fixed coords, flips below near viewport top
    "(function(){var TW=340,MG=12;",
    "document.addEventListener('mouseover',function(e){",
    "var i=e.target.closest&&e.target.closest('.page-tip__icon');if(!i)return;",
    "var t=i.closest('.page-tip'),p=t&&t.querySelector('.page-tip__popup');if(!p)return;",
    "var r=i.getBoundingClientRect(),vw=window.innerWidth,vh=window.innerHeight;",
    "var ph=p.getBoundingClientRect().height||120;",
    "var x=Math.max(MG,Math.min(r.left+r.width/2-TW/2,vw-TW-MG));",
    "var below=r.top<ph+24;",
    "var y=below?r.bottom+10:r.top-ph-10;",
    "y=Math.max(MG,Math.min(y,vh-ph-MG));",
    "p.style.left=x+'px';p.style.top=y+'px';",
    "p.setAttribute('data-below',below?'1':'');",
    "});",
    "})()"
);

pub fn shell(options: LeptosOptions) -> impl IntoView {
    let nonce = leptos::nonce::use_nonce();
    let n = nonce.as_ref().map(|n| n.to_string()).unwrap_or_default();
    let csp = format!("default-src 'self'; script-src 'self' 'wasm-unsafe-eval' 'nonce-{n}'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' ws: wss: https:; worker-src 'self' blob:; object-src 'none'; base-uri 'self'");
    // The server picks the language once per request; the browser reads this same attribute before hydrating.
    let lang = initial_lang();
    view! {
        <!DOCTYPE html>
        <html lang=lang.code()>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
                <meta http-equiv="Content-Security-Policy" content=csp/>
                <meta name="theme-color" content="#18191b"/>
                <meta name="color-scheme" content="dark light"/>
                <link rel="icon" href=crate::assets::versioned("/favicon.svg") type="image/svg+xml" sizes="any"/>
                <meta name="asset-ver" content=crate::assets::asset_ver()/>
                <link rel="stylesheet" href=crate::assets::versioned("/app.css")/>
                <link rel="stylesheet" href=crate::assets::versioned("/vendor/xterm.css")/>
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
    provide_i18n();
    view! {
        <Title text=t("meta.title")/>
        <Meta name="description" content=t("meta.description")/>
        <Router>
            <Routes fallback=|| view! { <NotFound/> }>
                <Route path=path!("/login") view=pages::login::LoginPage/>
                <ParentRoute path=path!("") view=Shell>
                    <Route path=path!("/") view=pages::overview::OverviewPage/>
                    <Route path=path!("/tunnels") view=pages::tunnels::TunnelsPage/>
                    <Route path=path!("/applications") view=pages::applications::ApplicationsPage/>
                    <Route path=path!("/policies") view=pages::policies::PoliciesPage/>
                    <Route path=path!("/mail") view=pages::mail::MailPage/>
                    <Route path=path!("/dns") view=pages::dns::DnsPage/>
                    <Route path=path!("/drive") view=pages::drive::DrivePage/>
                    <Route path=path!("/databases") view=pages::databases::DatabasesPage/>
                    <Route path=path!("/rules") view=pages::rules::RulesPage/>
                    <Route path=path!("/workers") view=pages::workers::WorkersPage/>
                    <Route path=path!("/pages") view=pages::cloud_deploy::DeployPage/>
                    <Route path=path!("/publish") view=pages::deploy::QuickDeployPage/>
                    <Route path=path!("/deploy") view=pages::cloud_deploy::DeployPage/>
                    <Route path=path!("/quick-deploy") view=pages::deploy::QuickDeployPage/>
                    <Route path=path!("/ssh") view=pages::ssh::SshPage/>
                    <Route path=path!("/remote-access") view=pages::remote_access::RemoteAccessPage/>
                    <Route path=path!("/mcp-server") view=pages::mcp::McpPage/>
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
            <EmptyState icon="search" title=t("app.not_found_title") body=t("app.not_found_body")>
                <a class="btn btn--primary" href="/">{t("app.back_overview")}</a>
            </EmptyState>
        </main>
    }
}

#[component]
fn Splash() -> impl IntoView {
    view! { <div class="login" role="status" aria-label=t("common.loading")><SkeletonRows n=4/></div> }
}

/// Signed-in frame. Loads the session once; every page below reads it from context.
#[component]
fn Shell() -> impl IntoView {
    let session = Resource::new(|| (), |_| get_session());
    view! {
        <Title text=t("meta.title_short")/>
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

    crate::onboarding::provide(app.account, app.accounts.len());
    crate::onboarding::readiness::provide();

    let csrf = app.csrf.clone();
    let accounts = app.accounts.clone();
    let account = app.account;
    let close = move |_| menu.set(false);
    view! {
        <a class="skip-link" href="#main">{t("app.skip")}</a>
        <Show when=move || offline.get()><div class="offline" role="alert">{t("app.offline")}</div></Show>
        <div class="app">
            <aside class="rail" data-open=move || menu.get().to_string() aria-label=t("app.primary_nav")>
                <div class="rail__header">
                    <a href="/" class="brand brand--link" aria-label="FlareArc — Trang tổng quan"><Mark/><span>"Flare"<b>"Arc"</b></span></a>
                    <span class="rail__version">{crate::version::label()}</span>
                </div>
                <div class="acct">
                    <label class="sr-only" for="acct-select">{t("app.cloudflare_account")}</label>
                    <select id="acct-select" data-tour="shell.account" class="select" prop:value=move || account.get() on:change=move |e| { let v = event_target_value(&e); local_set("flarearc.account", &v); account.set(v); }>
                        {accounts.into_iter().map(|a| { let id = a.id.clone(); let sel = id.clone(); view! { <option value=id selected=move || account.get() == sel>{a.name}</option> } }).collect_view()}
                    </select>
                </div>
                <nav class="nav" on:click=close>
                    <A href="/" exact=true><Icon name="overview"/>{t("nav.overview")}</A>
                    <div class="nav__label">{t("nav.connect")}</div>
                    <A href="/tunnels"><Icon name="tunnel"/>{t("nav.tunnels")}</A>
                    <A href="/pages"><Icon name="rocket"/>{t("nav.deploy")}</A>
                    <A href="/workers"><Icon name="code"/>"Workers"</A>
                    <A href="/publish"><Icon name="activity"/>{t("nav.quick_deploy")}</A>
                    <A href="/ssh"><Icon name="terminal"/>{t("nav.ssh")}</A>
                    <A href="/remote-access"><Icon name="monitor"/>{t("nav.remote_access")}</A>
                    <A href="/mcp-server"><Icon name="link"/>{t("nav.mcp")}</A>
                    <A href="/drive"><Icon name="folder"/>{t("drive.title")}</A>
                    <A href="/databases"><Icon name="database"/>{t("d1.title")}</A>
                    <div class="nav__label">{t("nav.protect")}</div>
                    <A href="/applications"><Icon name="shield"/>{t("nav.applications")}</A>
                    <A href="/policies"><Icon name="policy"/>{t("nav.policies")}</A>
                    <div class="nav__label">{t("nav.zones")}</div>
                    <A href="/dns"><Icon name="globe"/>{t("nav.dns")}</A>
                    <A href="/mail"><Icon name="mail"/>{t("nav.mail")}</A>
                    <A href="/rules"><Icon name="redirect"/>{t("nav.rules")}</A>
                </nav>
                <div class="rail__foot"><crate::onboarding::HelpLauncher/>
                    // Settings shortcut is always visible — theme toggle and disconnect live there
                    <A href="/settings" attr:class="btn btn--ghost btn--sm rail__settings-btn" attr:aria-label=t("nav.settings")>
                        <Icon name="settings" small=true/>
                        {t("nav.settings")}
                    </A>
                </div>
            </aside>
            <Show when=move || menu.get()><div class="scrim scrim--rail" on:click=close></div></Show>
            <div class="main">
                <div class="topbar">
                    <button class="btn btn--icon" aria-label=t("app.open_menu") aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|m| *m = !*m)><Icon name="menu"/></button>
                    <a href="/" class="brand brand--link" aria-label="FlareArc — Trang tổng quan"><Mark/><span>"Flare"<b>"Arc"</b></span></a>
                    <crate::onboarding::HelpLauncher/>
                </div>
                <main id="main" class="page" tabindex="-1">
                    <Outlet/>
                </main>
            </div>
        </div>
        <Toasts/>
        <crate::onboarding::GuidanceRoot/>
    }
}
