use crate::components::*;
use crate::i18n::t;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

fn message(code: &str) -> Option<(bool, &'static str)> {
    Some(match code {
        "loggedout" => (true, "login.msg.loggedout"),
        "revoke" => (false, "login.msg.revoke"),
        "expired" => (false, "login.msg.expired"),
        "denied" => (false, "login.msg.denied"),
        "state" | "issuer" => (false, "login.msg.state"),
        "exchange" => (false, "login.msg.exchange"),
        "scope" => (false, "login.msg.scope"),
        "accounts" => (false, "login.msg.accounts"),
        "noaccount" => (false, "login.msg.noaccount"),
        "slow" => (false, "login.msg.slow"),
        "busy" => (false, "login.msg.busy"),
        "internal" => (false, "login.msg.internal"),
        _ => return None,
    })
}
#[component]
pub fn LoginPage() -> impl IntoView {
    let q = use_query_map();
    let note = move || q.with(|m| m.get("e").and_then(|c| message(&c)));
    let nonce = leptos::nonce::use_nonce().map(|n| n.to_string());
    view! {
        <Title text=t("meta.login_title")/>
        <div class="login">
            <header class="login__nav">
                <div class="brand"><Mark/><span>"Flare"<b>"Arc"</b></span></div>
                <div class="login__tools"><LangSwitcher compact=true/><nav class="links" aria-label=t("login.nav_page")><a class="link" href="#how">{t("login.nav_how")}</a><a class="btn btn--primary btn--sm" href="/auth/login" rel="external">{t("login.connect")}</a></nav></div>
            </header>
            <main id="top">
                <section class="hero" aria-labelledby="hero-h">
                    <div class="hero__ground" data-fx="grain-gradient" data-fx-seed="11" aria-hidden="true"></div>
                    <div class="hero__copy">
                        {move || note().map(|(ok, k)| view! { <div class=if ok { "notice notice--ok e-up" } else { "notice notice--bad e-up" } role="status"><Icon name=if ok { "check" } else { "alert" }/>{t(k)}</div> })}
                        <h1 id="hero-h">
                            <span class="ln"><span>{t("login.hero1")}</span></span>
                            <span class="ln"><span>{t("login.hero2")}</span></span>
                            <span class="ln"><span>{t("login.hero3")}</span></span>
                        </h1>
                        <p class="lead e-up">{t("login.lead")}</p>
                        <div class="actions e-up">
                            <a class="btn btn--primary btn--xl" href="/auth/login" rel="external">{t("login.connect_cf")}<span class="m-arrow"><Icon name="arrow-right"/></span></a>
                            <a class="btn btn--secondary btn--xl" href="#how">{t("login.see_more")}</a>
                        </div>
                        <p class="fact e-up"><span>{t("login.fact1")}</span><span>{t("login.fact2")}</span><span>{t("login.fact3")}</span></p>
                    </div>
                    <div class="hero__visual">
                        <div class="appframe" role="img" aria-label=t("login.preview_label")>
                            <div class="appframe__bar"><i></i><i></i><i></i><span>"flarearc / tunnels"</span></div>
                            <div class="appframe__body">
                                <div class="appframe__side">
                                    <div><Icon name="overview" small=true/>{t("nav.overview")}</div>
                                    <div class="on"><Icon name="tunnel" small=true/>{t("nav.tunnels")}</div>
                                    <div><Icon name="shield" small=true/>{t("nav.applications")}</div>
                                    <div><Icon name="globe" small=true/>{t("nav.dns")}</div>
                                    <div><Icon name="redirect" small=true/>{t("nav.rules")}</div>
                                    <div><Icon name="terminal" small=true/>{t("nav.ssh")}</div>
                                </div>
                                <div class="appframe__main">
                                    <div class="appframe__row"><b>{t("login.preview_routes")}</b><Badge tone="ok" text=t("login.preview_healthy") live=true/></div>
                                    <div class="appframe__row"><div>"grafana.example.com"<div class="mono">"http://localhost:3000"</div></div><Badge tone="accent" text=t("login.preview_access") live=false/></div>
                                    <div class="route-lane"></div>
                                    <div class="appframe__row"><div>"git.example.com"<div class="mono">"ssh://10.0.0.8:22"</div></div><Badge tone="info" text=t("login.preview_ssh") live=false/></div>
                                    <div class="route-lane"></div>
                                    <div class="appframe__row"><div>"files.example.com"<div class="mono">"https://nas.lan:8443"</div></div><Badge tone="plain" text=t("login.preview_public") live=false/></div>
                                    <div class="appframe__row"><span class="muted">{t("login.preview_cname")}</span><span class="mono">{t("login.preview_created")}</span></div>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>
                <section class="how" id="how" aria-labelledby="how-h">
                    <h2 id="how-h">{t("login.how_title")}</h2>
                    <div class="how__grid">
                        <article class="how__card"><span class="n">"01"</span><h3>{t("login.how1_title")}</h3><p>{t("login.how1_body")}</p></article>
                        <article class="how__card"><span class="n">"02"</span><h3>{t("login.how2_title")}</h3><p>{t("login.how2_body")}</p></article>
                        <article class="how__card"><span class="n">"03"</span><h3>{t("login.how3_title")}</h3><p>{t("login.how3_body")}</p></article>
                    </div>
                    <div class="how__iris">
                        <p>{t("login.trust")}</p>
                        <a class="btn btn--primary btn--xl" href="/auth/login" rel="external">{t("login.connect_cf")}</a>
                    </div>
                </section>
            </main>
            <footer class="login__foot">
                <span>{t("login.foot_tagline")}</span>
                <div class="login__foot-links">
                    <a class="link" href="https://github.com/NguyenMinhDuc163/FlareArc" rel="noopener noreferrer" target="_blank">{t("login.foot_github")}</a>
                    <a class="link" href="https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/" rel="noopener noreferrer" target="_blank">{t("login.foot_manage")}</a>
                    <span>{t("login.foot_copyright")}</span>
                </div>
            </footer>
            <script type="module" src=crate::assets::versioned("/js/login-fx.js") nonce=nonce></script>
        </div>
    }
}
