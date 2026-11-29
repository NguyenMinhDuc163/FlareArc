use crate::components::*;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

fn message(code: &str) -> Option<(bool, &'static str)> {
    Some(match code {
        "loggedout" => (true, "You are disconnected. Cloudflare has revoked the tokens."),
        "revoke" => (false, "You are disconnected here, but Cloudflare could not confirm the revoke. Remove FlareArc under Manage OAuth authorizations in your Cloudflare profile."),
        "expired" => (false, "That sign-in attempt or session expired. Connect again."),
        "denied" => (false, "Cloudflare did not grant access. Connect again and approve the requested permissions."),
        "state" | "issuer" => (false, "The sign-in response could not be verified, so it was discarded. Try again."),
        "exchange" => (false, "Cloudflare would not complete the sign-in. Check the client secret and the redirect URL registered on the OAuth client."),
        "scope" => (false, "The authorization is missing permission to read accounts. Connect again and approve every required permission."),
        "accounts" => (false, "Signed in, but your accounts could not be read from Cloudflare. Try again in a moment."),
        "noaccount" => (false, "No account was granted. Connect again and select at least one account on the consent screen."),
        "slow" => (false, "Wait a moment before starting another sign-in."),
        "busy" => (false, "The server is at its session limit. Try again shortly."),
        "internal" => (false, "Something went wrong on the server. Try again."),
        _ => return None,
    })
}

#[component]
pub fn LoginPage() -> impl IntoView {
    let q = use_query_map();
    let note = move || q.with(|m| m.get("e").and_then(|c| message(&c)));
    let nonce = leptos::nonce::use_nonce().map(|n| n.to_string());
    view! {
        <Title text="FlareArc: connect Cloudflare tunnels, Access and DNS"/>
        <div class="login">
            <header class="login__nav">
                <div class="brand"><Mark/><span>"Flare"<b>"Arc"</b></span></div>
                <nav class="links" aria-label="Page">
                    <a class="link" href="#how">"How access works"</a>
                    <a class="btn btn--primary btn--sm" href="/auth/login" rel="external">"Connect"</a>
                </nav>
            </header>
            <main id="top">
                <section class="hero" aria-labelledby="hero-h">
                    <div class="hero__ground" data-fx="grain-gradient" data-fx-seed="11" aria-hidden="true"></div>
                    <div class="hero__copy">
                        {move || note().map(|(ok, m)| view! { <div class=if ok { "notice notice--ok e-up" } else { "notice notice--bad e-up" } role="status"><Icon name=if ok { "check" } else { "alert" }/>{m}</div> })}
                        <h1 id="hero-h">
                            <span class="ln"><span>"Run Cloudflare"</span></span>
                            <span class="ln"><span>"tunnels, Access"</span></span>
                            <span class="ln"><span>"and DNS from one screen."</span></span>
                        </h1>
                        <p class="lead e-up">"FlareArc is a console for people who host their own services behind Cloudflare. Publish a hostname, protect it and point DNS at it in a single pass."</p>
                        <div class="actions e-up">
                            <a class="btn btn--primary btn--xl" href="/auth/login" rel="external">"Connect with Cloudflare"<span class="m-arrow"><Icon name="arrow-right"/></span></a>
                            <a class="btn btn--secondary btn--xl" href="#how">"See what it can do"</a>
                        </div>
                        <p class="fact e-up"><span>"OAuth 2.0 only"</span><span>"Tokens stay in server memory"</span><span>"No database"</span></p>
                    </div>
                    <div class="hero__visual">
                        <div class="appframe" role="img" aria-label="Preview of the FlareArc tunnels screen">
                            <div class="appframe__bar"><i></i><i></i><i></i><span>"flarearc / tunnels"</span></div>
                            <div class="appframe__body">
                                <div class="appframe__side">
                                    <div><Icon name="overview" small=true/>"Overview"</div>
                                    <div class="on"><Icon name="tunnel" small=true/>"Tunnels"</div>
                                    <div><Icon name="shield" small=true/>"Applications"</div>
                                    <div><Icon name="globe" small=true/>"DNS"</div>
                                    <div><Icon name="redirect" small=true/>"Rules"</div>
                                    <div><Icon name="terminal" small=true/>"SSH"</div>
                                </div>
                                <div class="appframe__main">
                                    <div class="appframe__row"><b>"Published routes"</b><Badge tone="ok" text="3 healthy" live=true/></div>
                                    <div class="appframe__row"><div>"grafana.example.com"<div class="mono">"http://localhost:3000"</div></div><Badge tone="accent" text="Access" live=false/></div>
                                    <div class="route-lane"></div>
                                    <div class="appframe__row"><div>"git.example.com"<div class="mono">"ssh://10.0.0.8:22"</div></div><Badge tone="info" text="Browser SSH" live=false/></div>
                                    <div class="route-lane"></div>
                                    <div class="appframe__row"><div>"files.example.com"<div class="mono">"https://nas.lan:8443"</div></div><Badge tone="plain" text="Public" live=false/></div>
                                    <div class="appframe__row"><span class="muted">"CNAME to the tunnel, proxied"</span><span class="mono">"created"</span></div>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>
                <section class="how" id="how" aria-labelledby="how-h">
                    <h2 id="how-h">"You approve it, the server holds it, you revoke it."</h2>
                    <div class="how__grid">
                        <article class="how__card"><span class="n">"01"</span><h3>"Consent on Cloudflare"</h3><p>"You sign in on dash.cloudflare.com, choose the account and see every permission before approving. FlareArc never sees your password and never asks for an API key."</p></article>
                        <article class="how__card"><span class="n">"02"</span><h3>"Tokens in memory only"</h3><p>"The access token lives in the server's RAM, behind an opaque session cookie. Nothing is written to disk. A restart or a disconnect clears it."</p></article>
                        <article class="how__card"><span class="n">"03"</span><h3>"Revoke whenever you want"</h3><p>"Disconnect revokes the tokens at Cloudflare. You can also remove FlareArc under Manage OAuth authorizations in your Cloudflare profile."</p></article>
                    </div>
                    <div class="how__iris">
                        <p>"While you are connected, the person running this server can act within the permissions you grant. If that is not acceptable, host FlareArc yourself."</p>
                        <a class="btn btn--primary btn--xl" href="/auth/login" rel="external">"Connect with Cloudflare"</a>
                    </div>
                </section>
            </main>
            <footer class="login__foot">
                <span>"FlareArc. Connect. Control. Simplify."</span>
                <a class="link" href="https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/" rel="noopener noreferrer" target="_blank">"Manage OAuth authorizations at Cloudflare"</a>
            </footer>
            <script type="module" src="/js/login-fx.js" nonce=nonce></script>
        </div>
    }
}
