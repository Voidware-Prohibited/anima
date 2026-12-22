use crate::components::navmenu::NavMenu;
use crate::components::user_menu::UserMenu;
use crate::pages::dashboard::Dashboard;
use crate::components::hamburger_button::HamburgerButton;
use crate::components::footer::Footer;
use crate::config::SiteConfig;
use crate::pages::login::LoginPage;
use leptos::prelude::*;
use leptos_fluent::{leptos_fluent, move_tr, I18n};
use leptos_meta::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};
use leptos_router::components::{Outlet, ParentRoute};
use crate::pages::branding::ConfigBranding;
use crate::pages::config_general::ConfigGeneral;
use crate::pages::gameserver::ConfigGameServer;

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

                /*<script src="https://cdn.jsdelivr.net/npm/tailwindcss/dist/lib.min.js"></script>
                <link href="https://cdn.jsdelivr.net/npm/tailwindcss/index.min.css" rel="stylesheet"/>*/
                <script src="https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4"></script>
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
            <Footer />
        </html>
    }
}

#[component]
pub fn ConfigShell() -> impl IntoView {
    view! {
        <div class="@container flex flex-row config-layout">
            <div class="basis-auto">
                <ul class="menu bg-base-200 rounded-box w-56">
                  <li>
                    <a href="/config/general/">
                        <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                              d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
                          </svg>
                        General
                    </a>
                  </li>
                  <li>
                    <a href="/config/branding/">
                        <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                            d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
                        </svg>
                        Branding
                    </a>
                  </li>
                  <li>
                    <a href="/config/gameserver/">
                        <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                            d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
                        </svg>
                        Game Server
                    </a>
                  </li>
                  <li>
                    <a href="/config/gameserverwizard/">
                        <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                            d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
                        </svg>
                        Game Server Wizard
                    </a>
                  </li>
                  <li>
                    <details open>
                      <summary>Services</summary>
                      <ul>
                        <li><a>Voice Chat</a></li>
                        <li><a>Text Chat</a></li>
                        <li>
                          <details open>
                            <summary>Parent</summary>
                            <ul>
                              <li><a>Submenu 1</a></li>
                              <li><a>Submenu 2</a></li>
                            </ul>
                          </details>
                        </li>
                      </ul>
                    </details>
                  </li>
                  <li><a>Item 3</a></li>
                </ul>
            </div>
            <div class="basis-full grow config-content">
                <div class="p-8 max-w-7xl mx-auto space-y-6 rounded-xl base-200">
                    <Outlet />
                </div>
            </div>
        </div>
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

        <Router>
            <div class="navbar bg-base-100 shadow-lg px-6">
                <HamburgerButton />
                <div class="flex-1">
                    <a class="text-xl text-primary font-bold" href="/">
                        <img src="/images/glyph.png" style="height: 35px; width: 35px;" />
                    </a>
                </div>
                <div class="flex-1">
                    <a class="text-xl text-primary font-bold" href="/">
                        // Uses config title if loaded, or falls back to your Fluent translation
                        {move_tr!("navbar-brand")}
                    </a>
                </div>

                <div class="flex items-right navwrapper">
                    <NavMenu />
                    <div class="flex-none flex items-center gap-2 navsettings">
                        <a class="btn btn-ghost btn-circle btn-sm" aria-label="Server Configuration" href="/config/branding">
                            <svg xmlns="http://w3.org" width="24" height="24" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                              <path fill-rule="evenodd" clip-rule="evenodd" d="M11.078 2.25c-.917 0-1.699.663-1.85 1.567L9.05 4.889c-.02.12-.115.26-.297.348a7.493 7.493 0 0 0-.986.57c-.166.115-.334.126-.45.083L6.3 5.508a1.875 1.875 0 0 0-2.282.819l-.922 1.597a1.875 1.875 0 0 0 .432 2.385l.84.692c.095.078.17.229.154.43a7.598 7.598 0 0 0 0 1.139c.015.2-.059.352-.153.43l-.841.692a1.875 1.875 0 0 0-.432 2.385l.922 1.597a1.875 1.875 0 0 0 2.282.818l1.019-.382c.115-.043.283-.031.45.082.312.214.641.405.985.57.182.088.277.228.297.35l.178 1.071c.151.904.933 1.567 1.85 1.567h1.844c.916 0 1.699-.663 1.85-1.567l.178-1.072c.02-.12.114-.26.297-.349.344-.165.673-.356.985-.57.167-.114.335-.125.45-.082l1.02.382a1.875 1.875 0 0 0 2.28-.819l.923-1.597a1.875 1.875 0 0 0-.432-2.385l-.84-.692c-.095-.078-.17-.229-.154-.43a7.614 7.614 0 0 0 0-1.139c-.016-.2.059-.352.153-.43l.84-.692c.708-.582.891-1.59.433-2.385l-.922-1.597a1.875 1.875 0 0 0-2.282-.818l-1.02.382c-.114.043-.282.031-.449-.083a7.49 7.49 0 0 0-.985-.57c-.183-.087-.277-.227-.297-.348l-.179-1.072a1.875 1.875 0 0 0-1.85-1.567h-1.843ZM12 15.75a3.75 3.75 0 1 0 0-7.5 3.75 3.75 0 0 0 0 7.5Z" />
                            </svg>
                        </a>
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
                                        <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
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
                        <UserMenu />
                    </div>
                </div>
            </div>

            <main class="mx-auto p-6">
                <Routes fallback=|| view! { <div class="p-8 text-center">"404 - Page Not Found"</div> }>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/login") view=LoginPage />
                    <ParentRoute path=path!("/config") view=ConfigShell>
                        <Route path=path!("general") view=ConfigGeneral />
                        <Route path=path!("branding") view=ConfigBranding />
                        <Route path=path!("gameserver") view=ConfigGameServer />
                    </ParentRoute>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <Dashboard />
    }
}
