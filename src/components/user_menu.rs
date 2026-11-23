use leptos::prelude::*;
use crate::auth::{get_current_user, LogoutUser};

#[component]
pub fn UserMenu() -> impl IntoView {
    let user_resource = Resource::new(|| (), |_| get_current_user());
    let logout_action = ServerAction::<LogoutUser>::new();

    // Re-fetch user state immediately after logout completes
    Effect::new(move |_| {
        if logout_action.version().get() > 0 && !logout_action.pending().get() {
            user_resource.refetch();
        }
    });

    view! {
        <div class="flex items-center ml-2 usermenu">
            <Suspense fallback=move || view! { <div class="skeleton w-9 h-9 rounded-full"></div> }>
                {move || {
                    user_resource.get().map(|res| match res {
                        Ok(Some(user)) => {
                            let initial = user
                                .username
                                .chars()
                                .next()
                                .unwrap_or('U')
                                .to_uppercase()
                                .to_string();

                            view! {
                                <div class="dropdown dropdown-end">
                                    <div tabindex="0" role="button" aria-label="User menu" style="display:inline;" class="btn btn-ghost btn-circle avatar">
                                        <div class="w-9 rounded-full ring-1 ring-base-content/20 overflow-hidden bg-neutral text-neutral-content flex items-center justify-center">
                                            {match user.avatar_url {
                                                Some(url) => view! {
                                                    <img src=url alt=user.username.clone() />
                                                }.into_any(),
                                                None => view! {
                                                    <svg xmlns="http://w3.org" width="24" height="24" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                                      <circle cx="12" cy="8" r="4" />
                                                      <path d="M4 20c0-4.4 3.6-8 8-8s8 3.6 8 8H4z" />
                                                    </svg>
                                                }.into_any(),
                                            }}
                                        </div>
                                    </div>

                                    <ul
                                        tabindex="0"
                                        class="menu menu-sm dropdown-content bg-base-200 rounded-box z-[100] mt-3 w-52 p-2 shadow-lg border border-base-300"
                                    >
                                        <li class="menu-title px-3 py-1.5 text-base-content font-semibold truncate">
                                            {user.username}
                                        </li>
                                        <div class="divider my-0"></div>
                                        <li>
                                            <button
                                                type="button"
                                                class="text-error font-medium"
                                                disabled=move || logout_action.pending().get()
                                                on:click=move |_| {
                                                    logout_action.dispatch(LogoutUser {});
                                                }
                                            >
                                                "Log out"
                                            </button>
                                        </li>
                                    </ul>
                                </div>
                            }.into_any()
                        }
                        _ => view! {
                            // Standard <a> tag (not Leptos <A>) so the browser navigates directly
                            // to the Axum OAuth redirect endpoint (/auth/login)
                            <a href="/login" class="btn btn-primary btn-sm">
                                "Log in"
                            </a>
                        }.into_any(),
                    })
                }}
            </Suspense>
        </div>
    }
}
