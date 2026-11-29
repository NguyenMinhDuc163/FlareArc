use crate::api::*;
use crate::components::*;
use crate::model::*;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;
use serde::Deserialize;

#[derive(Deserialize, Default, Clone)]
struct TermEvent {
    state: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    fingerprint: String,
}

/// Browser side of the terminal. Compiled to no-ops on the server.
#[cfg(feature = "hydrate")]
mod js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(
        inline_js = "export async function term_open(el, cb) { const m = await import('/js/terminal.js'); return m.open(el, cb); }"
    )]
    extern "C" {
        #[wasm_bindgen(catch)]
        async fn term_open(
            el: &web_sys::HtmlElement,
            cb: &js_sys::Function,
        ) -> Result<JsValue, JsValue>;
    }

    pub struct Term(JsValue);

    impl Term {
        pub async fn open(
            el: web_sys::HtmlElement,
            on_event: impl FnMut(String) + 'static,
        ) -> Option<Term> {
            let cb = Closure::<dyn FnMut(String)>::new(on_event);
            let h = term_open(&el, cb.as_ref().unchecked_ref()).await.ok()?;
            cb.forget();
            Some(Term(h))
        }
        fn call(&self, name: &str, arg: Option<&str>) {
            if let Ok(f) = js_sys::Reflect::get(&self.0, &name.into()) {
                if let Some(f) = f.dyn_ref::<js_sys::Function>() {
                    let _ = match arg {
                        Some(a) => f.call1(&self.0, &a.into()),
                        None => f.call0(&self.0),
                    };
                }
            }
        }
        pub fn connect(&self, json: &str) {
            self.call("connect", Some(json));
        }
        pub fn disconnect(&self) {
            self.call("disconnect", None);
        }
        pub fn copy(&self) {
            self.call("copy", None);
        }
        pub fn paste(&self) {
            self.call("paste", None);
        }
        pub fn refit(&self) {
            self.call("refit", None);
        }
        pub fn dispose(&self) {
            self.call("dispose", None);
        }
    }
}

#[cfg(not(feature = "hydrate"))]
mod js {
    pub struct Term;
    impl Term {
        pub fn connect(&self, _json: &str) {}
        pub fn disconnect(&self) {}
        pub fn copy(&self) {}
        pub fn paste(&self) {}
        pub fn refit(&self) {}
        pub fn dispose(&self) {}
    }
}

#[component]
pub fn SshPage() -> impl IntoView {
    let app = use_ap();
    let targets = Resource::new(move || app.ctx(), |c| ssh_targets(c));
    let apps = Resource::new(move || app.ctx(), |c| list_apps(c));

    view! {
        <Title text="SSH | FlareArc"/>
        <PageHead title="SSH" sub="A terminal in your browser for the hosts your operator approved. Credentials go straight to the SSH server and are never stored."/>
        {load(targets, 3, move |list| if list.is_empty() {
            view! { <NoTargets apps/> }.into_any()
        } else {
            view! { <Terminal list/> }.into_any()
        })}
    }
}

#[component]
fn NoTargets(apps: Resource<Result<Vec<AccessApp>, AppError>>) -> impl IntoView {
    view! {
        <section class="panel">
            <EmptyState icon="terminal" title="No SSH target is enabled for this account" body="The integrated terminal only connects to hosts the server operator lists in SSH_ALLOWED_TARGETS for your Cloudflare account. Nothing is open by default, and you cannot add a host from the browser. If you run this server yourself, see the README, section Web SSH."/>
        </section>
        <section class="panel" aria-labelledby="ssh-browser">
            <div class="panel__head"><h2 id="ssh-browser">"Cloudflare browser SSH"</h2></div>
            {load(apps, 3, |list| {
                let ssh: Vec<AccessApp> = list.into_iter().filter(|a| a.app_type == "ssh").collect();
                if ssh.is_empty() {
                    view! { <EmptyState icon="shield" title="No browser SSH applications" body="Create an Access application of type SSH and Cloudflare serves a terminal at its hostname, with no connector on your side beyond the tunnel."><a class="btn btn--primary" href="/applications?new=1">"Add an SSH application"</a></EmptyState> }.into_any()
                } else {
                    view! { <div class="table-wrap"><table class="table"><tbody>{ssh.into_iter().map(|a| { let host = a.destinations.first().cloned().unwrap_or_default().split('/').next().unwrap_or("").to_string(); view! { <tr>
                        <td><span class="cell-main">{a.name}</span><div class="cell-sub">{host.clone()}</div></td>
                        <td class="cell-actions"><a class="btn btn--secondary btn--sm" href=format!("https://{host}") target="_blank" rel="noopener noreferrer"><Icon name="external" small=true/>"Open browser SSH"</a></td></tr> }}).collect_view()}</tbody></table></div> }.into_any()
                }
            })}
        </section>
    }
}

#[component]
fn Terminal(list: Vec<SshTargetInfo>) -> impl IntoView {
    let app = use_ap();
    let target = RwSignal::new(list.first().map(|t| t.id.clone()).unwrap_or_default());
    let username = RwSignal::new(String::new());
    let method = RwSignal::new("password");
    let password = RwSignal::new(String::new());
    let key = RwSignal::new(String::new());
    let passphrase = RwSignal::new(String::new());
    let state = RwSignal::new(String::from("idle"));
    let message = RwSignal::new(String::new());
    let host_prompt: RwSignal<Option<String>> = RwSignal::new(None);
    let accepted: RwSignal<Option<String>> = RwSignal::new(None);
    let full = RwSignal::new(false);
    let host_open = RwSignal::new(false);
    let el = NodeRef::<leptos::html::Div>::new();
    // The JS handle is not Send, so it lives in local storage in the browser only.
    #[cfg(feature = "hydrate")]
    let term: StoredValue<Option<js::Term>, LocalStorage> = StoredValue::new_local(None);
    #[cfg(not(feature = "hydrate"))]
    let term: StoredValue<Option<js::Term>> = StoredValue::new(None);

    let build = move || -> Result<String, String> {
        let u = username.get_untracked();
        if u.trim().is_empty() {
            return Err("Enter a username.".into());
        }
        let auth = if method.get_untracked() == "password" {
            if password.get_untracked().is_empty() {
                return Err("Enter a password.".into());
            }
            serde_json::json!({"method": "password", "password": password.get_untracked()})
        } else {
            if key.get_untracked().trim().is_empty() {
                return Err("Paste a private key.".into());
            }
            serde_json::json!({"method": "key", "private_key": key.get_untracked(), "passphrase": Some(passphrase.get_untracked()).filter(|p| !p.is_empty())})
        };
        Ok(serde_json::json!({"account": app.ctx().account, "target": target.get_untracked(), "username": u.trim(), "auth": auth, "accept_fingerprint": accepted.get_untracked()}).to_string())
    };

    let on_event = move |s: String| {
        let Ok(ev) = serde_json::from_str::<TermEvent>(&s) else {
            return;
        };
        match ev.state.as_str() {
            "hostkey" => {
                host_prompt.set(Some(ev.fingerprint));
                host_open.set(true);
                state.set("idle".into());
                message.set("Confirm the host key to continue.".into());
            }
            "ready" => {
                state.set("ready".into());
                message.set(String::new());
                password.set(String::new());
                key.set(String::new());
                passphrase.set(String::new());
            }
            "connecting" => {
                state.set("connecting".into());
                message.set(String::new());
            }
            "error" => {
                state.set("idle".into());
                message.set(ev.message);
            }
            _ => {
                state.set("idle".into());
                message.set(ev.message);
            }
        }
    };

    let connect = move |_| {
        let json = match build() {
            Ok(j) => j,
            Err(m) => {
                message.set(m);
                return;
            }
        };
        message.set(String::new());
        #[cfg(feature = "hydrate")]
        {
            use wasm_bindgen::JsCast;
            let json2 = json.clone();
            if let Some(t) = term.with_value(|t| t.as_ref().map(|_| ())) {
                let _ = t;
                term.with_value(|t| {
                    if let Some(t) = t {
                        t.connect(&json2);
                    }
                });
                return;
            }
            if let Some(div) = el.get() {
                let html: web_sys::HtmlElement = div.unchecked_into();
                leptos::task::spawn_local(async move {
                    match js::Term::open(html, on_event).await {
                        Some(t) => {
                            t.connect(&json2);
                            term.set_value(Some(t));
                        }
                        None => message.set("The terminal could not be loaded.".into()),
                    }
                });
            }
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = json;
    };
    let disconnect = move |_| {
        term.with_value(|t| {
            if let Some(t) = t {
                t.disconnect();
            }
        })
    };
    on_cleanup(move || {
        term.with_value(|t| {
            if let Some(t) = t {
                t.dispose();
            }
        })
    });
    let trust = Callback::new(move |_| {
        accepted.set(host_prompt.get_untracked());
        host_open.set(false);
        connect(());
    });
    Effect::new(move |_| {
        full.track();
        term.with_value(|t| {
            if let Some(t) = t {
                t.refit();
            }
        });
    });
    let busy = Signal::derive(move || state.get() == "connecting");

    view! {
        <div class="term-shell">
            <form class="panel panel__body stack" on:submit=move |e| { e.prevent_default(); connect(()); }>
                <Field label="Target"><select class="select" prop:value=move || target.get() on:change=move |e| { target.set(event_target_value(&e)); accepted.set(None); }>
                    {list.into_iter().map(|t| { let id = t.id.clone(); view! { <option value=id.clone() selected=move || target.get() == id>{t.label}</option> } }).collect_view()}</select></Field>
                <Field label="Username"><input class="input" autocomplete="off" spellcheck="false" prop:value=move || username.get() on:input=move |e| username.set(event_target_value(&e))/></Field>
                <div class="tabs" role="tablist" aria-label="Authentication">
                    <button type="button" role="tab" aria-selected=move || (method.get() == "password").to_string() on:click=move |_| method.set("password")>"Password"</button>
                    <button type="button" role="tab" aria-selected=move || (method.get() == "key").to_string() on:click=move |_| method.set("key")>"Private key"</button>
                </div>
                <Show when=move || method.get() == "password" fallback=move || view! {
                    <Field label="Private key" hint="OpenSSH, PEM or PuTTY format. Used once, kept only in memory."><textarea class="textarea input--mono" rows="5" spellcheck="false" autocomplete="off" prop:value=move || key.get() on:input=move |e| key.set(event_target_value(&e))></textarea></Field>
                    <Field label="Passphrase (if any)"><input class="input" type="password" autocomplete="off" prop:value=move || passphrase.get() on:input=move |e| passphrase.set(event_target_value(&e))/></Field>
                }>
                    <Field label="Password"><input class="input" type="password" autocomplete="off" prop:value=move || password.get() on:input=move |e| password.set(event_target_value(&e))/></Field>
                </Show>
                <p class="form-status" role="status" style="color:var(--bad)">{move || message.get()}</p>
                <div class="actions">
                    <Show when=move || state.get() != "ready" fallback=move || view! { <button class="btn btn--danger" type="button" on:click=disconnect>"Disconnect"</button> }>
                        <button class="btn btn--primary" type="submit" class:is-busy=move || busy.get() disabled=move || busy.get()><Icon name="terminal" small=true/>"Connect"</button>
                    </Show>
                </div>
                <div class="inline-note"><Icon name="lock"/><div>"The server checks the host key against its known_hosts file. A new host asks you to confirm its fingerprint, and a changed key is refused."</div></div>
            </form>
            <div class="term-frame" data-full=move || full.get().to_string()>
                <div class="term-bar">
                    <span class="row"><Badge tone=if false { "ok" } else { "plain" } text="Terminal" live=false/>{move || match state.get().as_str() { "ready" => "Connected", "connecting" => "Connecting…", _ => "Not connected" }}</span>
                    <span class="row" style="gap:2px">
                        <button class="btn btn--icon" aria-label="Copy selection" on:click=move |_| term.with_value(|t| if let Some(t) = t { t.copy(); })><Icon name="copy" small=true/></button>
                        <button class="btn btn--icon" aria-label="Paste" on:click=move |_| term.with_value(|t| if let Some(t) = t { t.paste(); })><Icon name="link" small=true/></button>
                        <button class="btn btn--icon" aria-label="Toggle full screen" on:click=move |_| full.update(|f| *f = !*f)><Icon name="fullscreen" small=true/></button>
                    </span>
                </div>
                <div class="term-body" node_ref=el></div>
            </div>
        </div>
        <Confirm open=host_open title="Trust this host key?" confirm="Trust and connect" pending=false on_confirm=trust>
            <p>"This host is not in the server's known_hosts. Compare the fingerprint with one you got from a trusted source, such as the host's console or your provisioning notes."</p>
            <pre class="copybox mono" style="padding:var(--s-3);overflow-wrap:anywhere;white-space:pre-wrap">{move || host_prompt.get().unwrap_or_default()}</pre>
            <p class="muted" style="font-size:14px">"Only this connection is pinned. Add the key to known_hosts on the server to remember it."</p>
        </Confirm>
    }
}
