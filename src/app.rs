use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, hooks::*, StaticSegment};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Copy, Clone, Debug)]
pub struct ActiveLocale(pub Memo<String>);

static TRANSLATIONS_EN: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
static TRANSLATIONS_JP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

pub fn get_fluent_text(lang: &str, key: &str) -> String {
    let en_map = TRANSLATIONS_EN.get_or_init(|| {
        let mut m = HashMap::new();
        for line in include_str!("../locales/en-US/main.ftl").lines() {
            if let Some((k, v)) = line.trim().split_once('=') { m.insert(k.trim(), v.trim()); }
        }
        m
    });

    let jp_map = TRANSLATIONS_JP.get_or_init(|| {
        let mut m = HashMap::new();
        for line in include_str!("../locales/ja/main.ftl").lines() {
            if let Some((k, v)) = line.trim().split_once('=') { m.insert(k.trim(), v.trim()); }
        }
        m
    });

    let text_slice = match lang {
        "jp" | "ja" => jp_map.get(key).copied().unwrap_or(key),
        _ => en_map.get(key).copied().unwrap_or(key),
    };
    text_slice.to_string()
}

// 📦 Your core application router manager node shell
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Router>
            <Routes fallback=|| view! { <div class="p-8 text-center text-error font-bold">"404 - Endpoint Matrix Missing"</div> }>
                <Route path=StaticSegment("") view=MainLayout/>
            </Routes>
        </Router>
    }
}

#[component]
fn MainLayout() -> impl IntoView {
    let query = use_query_map();
    let current_lang = Memo::new(move |_| {
        query.with(|q| q.get("lang").unwrap_or_else(|| "en-US".to_string()))
    });

    provide_context(ActiveLocale(current_lang));

    view! {
        // Dynamic binding updates the page tag root smoothly
        <Html attr:lang=move || current_lang.get() />
        <Title text="Game Orchestration Portal" />

        <div class="navbar bg-base-100 shadow-lg px-6">
            <div class="flex-1">
                <a class="btn btn-ghost text-xl text-primary font-bold">
                    {move || get_fluent_text(&current_lang.get(), "navbar-brand")}
                </a>
            </div>
            <div class="flex-none gap-4">
                <div class="dropdown dropdown-end">
                    <div tabindex="0" role="button" class="btn btn-ghost btn-sm rounded-btn">
                        "🌐 " {move || current_lang.get().to_uppercase()}
                    </div>
                    <ul tabindex="0" class="menu dropdown-content bg-base-100 rounded-box z-50 mt-4 w-44 p-2 shadow-2xl border border-base-200">
                        <li><a href="?lang=en-US" class=move || if current_lang.get() == "en-US" { "active font-bold" } else { "" }>"English"</a></li>
                        <li><a href="?lang=ja" class=move || if current_lang.get() == "ja" { "active font-bold" } else { "" }>"日本語"</a></li>
                    </ul>
                </div>
            </div>
        </div>
        <Dashboard />
    }
}

#[component]
fn Dashboard() -> impl IntoView {
    let locale_ctx = use_context::<ActiveLocale>().expect("ActiveLocale context missing.");
    let current_lang = locale_ctx.0;
    let player_count = RwSignal::new(14204);

    view! {
        <div class="p-8 max-w-7xl mx-auto space-y-6">
            <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                <div class="card bg-base-100 shadow-xl border-t-4 border-success">
                    <div class="card-body">
                        <h2 class="card-title text-base-content/60 uppercase text-xs font-bold tracking-wider">
                            {move || get_fluent_text(&current_lang.get(), "fleet-health-title")}
                        </h2>
                        <p class="text-4xl font-extrabold text-success">
                            {move || get_fluent_text(&current_lang.get(), "fleet-health-status")}
                        </p>
                    </div>
                </div>
                <div class="card bg-base-100 shadow-xl border-t-4 border-primary">
                    <div class="card-body">
                        <h2 class="card-title text-base-content/60 uppercase text-xs font-bold tracking-wider">
                            {move || get_fluent_text(&current_lang.get(), "player-load-title")}
                        </h2>
                        <p class="text-4xl font-extrabold text-primary">{player_count}</p>
                    </div>
                </div>
            </div>
        </div>
    }
}
