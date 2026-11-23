use leptos::prelude::*;
use leptos_fluent::move_tr;

#[component]
pub fn Dashboard() -> impl IntoView {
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
