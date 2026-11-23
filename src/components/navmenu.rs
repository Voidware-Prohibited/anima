use leptos::prelude::*;

#[component]
pub fn NavMenu() -> impl IntoView {

    view! {
        <nav aria-label="Main Navigation" class="navmenu">
            <ul class="menu menu-vertical md:menu-horizontal bg-base-100 rounded-box shadow-md w-56 md:w-auto">
              <li><a class="active" href="/">Status</a></li>
              <li><a>Connections</a></li>
              <li><a>Events</a></li>
              <li><a>Resources</a></li>
              <li><a>Logs</a></li>
            </ul>
        </nav>
    }
}
