use leptos::prelude::*;
use crate::auth::{get_current_user, LogoutUser};

#[component]
pub fn HamburgerButton() -> impl IntoView {

    view! {
        <div class="nav-trigger">
                    <button class="btn btn-square btn-ghost" aria-label="Open menu">
                      <svg
                        xmlns="http://www.w3.org/2000/svg"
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
    }
}
