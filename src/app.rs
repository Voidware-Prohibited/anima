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

#[component]
fn MainLayout() -> impl IntoView {
    let i18n = expect_context::<I18n>();

    view! {
        <Html attr:lang=move || i18n.language.get().id.to_string() />
        <Title text="Game Orchestration Portal" />

        <div class="navbar bg-base-100 shadow-lg px-6">
            <div class="flex-1">
                <a class="btn btn-ghost text-xl text-primary font-bold">
                    {move_tr!("navbar-brand")}
                </a>
            </div>

            <div class="flex-none gap-4">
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
            </div>
        </div>
    }
}
