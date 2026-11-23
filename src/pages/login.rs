use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use crate::auth::AdminLogin;

#[component]
pub fn LoginPage() -> impl IntoView {
    let login_action = ServerAction::<AdminLogin>::new();
    let navigate = use_navigate();

    let (username, set_username) = signal(String::new());
    let (password, set_password) = signal(String::new());

    // Redirect to home once admin login succeeds
    Effect::new(move |_| {
        if let Some(Ok(())) = login_action.value().get() {
            let _ = window().location().set_href("/");
        }
    });

    view! {
        <div class="min-h-[70vh] flex items-center justify-center px-4">
            <div class="card w-full max-w-md bg-base-200 shadow-xl border border-base-300">
                <div class="card-body gap-4">
                    <h2 class="card-title text-2xl justify-center">"Sign In"</h2>

                    // Primary login for regular players via OAuth2
                    <a href="/auth/oauth/login" class="btn btn-primary w-full">
                        "Continue with OAuth"
                    </a>

                    <div class="divider text-xs opacity-60">"ADMIN ACCESS"</div>

                    // Default password login for Admin
                    <form
                        class="flex flex-col gap-3"
                        on:submit=move |ev| {
                            ev.prevent_default();
                            login_action.dispatch(AdminLogin {
                                username: username.get(),
                                password: password.get(),
                            });
                        }
                    >
                        <input
                            type="text"
                            placeholder="Admin username"
                            class="input input-bordered w-full"
                            required
                            prop:value=username
                            on:input=move |ev| set_username.set(event_target_value(&ev))
                        />
                        <input
                            type="password"
                            placeholder="Password"
                            class="input input-bordered w-full"
                            required
                            prop:value=password
                            on:input=move |ev| set_password.set(event_target_value(&ev))
                        />

                        {move || {
                            login_action.value().get().and_then(|res| res.err()).map(|err| {
                                view! {
                                    <div class="alert alert-error text-sm py-2">
                                        <span>{err.to_string()}</span>
                                    </div>
                                }
                            })
                        }}

                        <button
                            type="submit"
                            class="btn btn-neutral w-full"
                            disabled=move || login_action.pending().get()
                        >
                            {move || if login_action.pending().get() { "Signing in..." } else { "Admin Login" }}
                        </button>
                    </form>
                </div>
            </div>
        </div>
    }
}
