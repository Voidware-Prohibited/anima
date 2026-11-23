use crate::config::SiteConfig;
use leptos::prelude::*;
use leptos_fluent::{I18n, leptos_fluent, move_tr};
use leptos_meta::*;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    // Initializes the I18n context and wraps <MainLayout /> in its provider
    leptos_fluent! {
        children: view! { <MainLayout /> },
        locales: "./locales",
        languages: "locales/languages.json5",
        default_language: "en-US",
        set_language_to_local_storage: true,
        local_storage_key: "anima_lang",
        set_language_to_cookie: true,
        cookie_name: "anima_lang",
        initial_language_from_cookie: true,
        initial_language_from_local_storage: true,
    }
}

#[server]
pub async fn get_site_config() -> Result<SiteConfig, ServerFnError> {
    let config = expect_context::<std::sync::Arc<crate::config::AppConfig>>();
    Ok(config.site.clone())
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="UTF-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1.0" />

                <script src="https://cdn.jsdelivr.net/npm/tailwindcss/dist/lib.min.js"></script>
                <link href="https://cdn.jsdelivr.net/npm/tailwindcss/index.min.css" rel="stylesheet"/>
                <script src="https://cdn.jsdelivr.net/npm/daisyui/index.min.js"></script>
                <link href="https://cdn.jsdelivr.net/npm/daisyui/daisyui.min.css" rel="stylesheet"/>
                <link href="/pkg/anima.css" rel="stylesheet"/>

                // Required for Leptos client-side WASM hydration (dropdowns, signals, etc.)
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body class="bg-base-300 min-h-screen">
                <App />
            </body>
        </html>
    }
}

#[component]
fn MainLayout() -> impl IntoView {
    let i18n = expect_context::<I18n>();
    // Defaults to dark theme; toggles between "dark" and "light" on click
    let is_dark = RwSignal::new(true);

    // Fetches site config on SSR and serializes it into the HTML for client hydration
    let site_config = Resource::new(|| (), |_| get_site_config());

    let page_title = move || {
        site_config
            .get()
            .and_then(|res| res.ok())
            .map(|site| site.title)
            .unwrap_or_else(|| "Anima API Dashboard".to_string())
    };

    view! {
        <Html
            attr:lang=move || i18n.language.get().id.to_string()
            attr:data-theme=move || if is_dark.get() { "dark" } else { "light" }
        />
        <Title text={move_tr!("window-title")} />

        <div class="navbar bg-base-100 shadow-lg px-6">
            <div class="nav-trigger">
                <button class="btn btn-square btn-ghost" aria-label="Open menu">
                  <svg
                    xmlns="http://w3.org"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                    class="inline-block h-5 w-5 stroke-current"
                  >
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M4 6h16M4 12h16M4 18h16"
                    ></path>
                  </svg>
                </button>
            </div>
            <div class="flex-1">
                <a class="text-xl text-primary font-bold" href="/">
                    <img src="images/glyph.png" style="height: 35px; width: 35px;" />
                </a>
            </div>
            <div class="flex-1">
                <a class="text-xl text-primary font-bold" href="/">
                    // Uses config title if loaded, or falls back to your Fluent translation
                    {move_tr!("navbar-brand")}
                </a>
            </div>

            <div class="flex items-right navwrapper">
                <nav aria-label="Main Navigation" class="navmenu">
                    <ul class="menu menu-vertical md:menu-horizontal bg-base-100 rounded-box shadow-md w-56 md:w-auto">
                      <li><a class="active">Home</a></li>
                      <li><a>Products</a></li>
                      <li><a>Resources</a></li>
                      <li><a>Pricing</a></li>
                    </ul>
                </nav>
                <div class="flex-none flex items-center gap-2 navsettings">
                    // Sun / Moon Theme Toggle Button
                    <button type="button" class="btn btn-ghost btn-circle btn-sm" aria-label="Toggle color theme" on:click=move |_| is_dark.update(|dark| *dark = !*dark)>
                        {move || {
                            if is_dark.get() {
                                // Sun SVG (shown in dark mode to switch to light)
                                view! {
                                    <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                                        <path stroke-linecap="round" stroke-linejoin="round" d="M12 3v1m0 16v1m9-9h-1M4 12H3m15.364 6.364l-.707-.707M6.343 6.343l-.707-.707m12.728 0l-.707.707M6.343 17.657l-.707.707M16 12a4 4 0 11-8 0 4 4 0 018 0z"/>
                                    </svg>
                                }
                                    .into_any()
                            } else {
                                // Moon SVG (shown in light mode to switch to dark)
                                view! {
                                    <svg  xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                                        <path stroke-linecap="round" stroke-linejoin="round" d="M20.354 15.354A9 9 0 018.646 3.646 9.003 9.003 0 0012 21a9.003 9.003 0 008.354-5.646z"/>
                                    </svg>
                                }
                                    .into_any()
                            }
                        }}
                    </button>

                    <div class="dropdown dropdown-end">
                        <div tabindex="0" role="button" class="btn btn-ghost btn-sm rounded-btn">
                            "🌐 " {move || i18n.language.get().id.to_string().to_uppercase()}
                        </div>

                        <ul
                            tabindex="0"
                            class="menu dropdown-content bg-base-100 rounded-box z-50 mt-4 w-52 p-2 shadow-2xl border border-base-200"
                        >
                            {i18n
                                .languages
                                .iter()
                                .map(|&lang| {
                                    let is_active = move || i18n.language.get() == lang;
                                    view! {
                                        <li>
                                            <button
                                                type="button"
                                                class=move || {
                                                    if is_active() { "active font-bold" } else { "" }
                                                }
                                                on:click=move |_| {
                                                    i18n.language.set(lang);
                                                }
                                            >
                                                {lang.name}
                                                {move || is_active().then_some(" ✓")}
                                            </button>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>
                </div>
            </div>
        </div>

        <Dashboard />
    }
}


#[component]
fn Dashboard() -> impl IntoView {
    let player_count = RwSignal::new(14204);

    view! {
        <div class="p-8 max-w-7xl mx-auto space-y-6">
            <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                <div class="card bg-base-100 shadow-xl border-t-4 border-success">
                    <div class="card-body">
                        <h2 class="card-title text-base-content/60 uppercase text-xs font-bold tracking-wider">
                            {move_tr!("fleet-health-title")}
                        </h2>
                        <p class="text-4xl font-extrabold text-success">
                            {move_tr!("fleet-health-status")}
                        </p>
                    </div>
                </div>
                <div class="card bg-base-100 shadow-xl border-t-4 border-primary">
                    <div class="card-body">
                        <h2 class="card-title text-base-content/60 uppercase text-xs font-bold tracking-wider">
                            {move_tr!("player-load-title")}
                        </h2>
                        <p class="text-4xl font-extrabold text-primary">{player_count}</p>
                    </div>
                </div>
                <div class="card bg-base-100 shadow-xl border-t-4 border-success">
                    <div class="card-body">
                        <h2 class="card-title text-base-content/60 uppercase text-xs font-bold tracking-wider">
                            {move_tr!("fleet-health-title")}
                        </h2>
                        <p class="text-4xl font-extrabold text-success">
                            {move_tr!("fleet-health-status")}
                        </p>
                    </div>
                </div>
                <div class="card bg-base-100 shadow-xl border-t-4 border-primary">
                    <div class="card-body">
                        <h2 class="card-title text-base-content/60 uppercase text-xs font-bold tracking-wider">
                            {move_tr!("player-load-title")}
                        </h2>
                        <p class="text-4xl font-extrabold text-primary">{player_count}</p>
                    </div>
                </div>
            </div>
        </div>
    }
}
