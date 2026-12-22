use leptos::prelude::*;
use leptos_fluent::move_tr;

#[component]
pub fn ConfigGameServer() -> impl IntoView {

    view! {
            <div class="grid grid-cols-1 md:grid-cols-1 gap-6">

                <button class="btn btn-neutral btn-outline">Connect Game Server</button>

                <div class="card bg-base-100 w-full h-[400px] shadow-sm">
                  <div class="relative w-full overflow-hidden rounded-lg">
                    <img src="https://picsum.photos/id/10/800" alt="Description" class="h-64 w-full object-cover" />
                    <div class="absolute inset-x-0 p-4 bottom-0 bg-gradient-to-t from-black/80 via-black/40 to-transparent flex">
                        <div class="w-48 object-cover" style="padding: 0 16px">
                            <img
                              src="https://picsum.photos/id/96/96/96"
                              alt="Shoes" class="w-48 h48 object-cover shadow-sm rounded"/>
                        </div>
                        <div class="flex w-full items-end" style="padding: 0 16px">
                            <h2 class="card-title w-full">[SRV-001] This will be the Server Name Preview Text</h2>
                            <p class="w-[100px]" style="margin-left: 16px">000/000</p>
                        </div>
                    </div>
                  </div>
                  <div class="card-body">
                    <p>AMD Ryzen Gazillion Trillion</p>
                    <p>AMD RTX Gazillion Trillion</p>
                    <p>Gazillion Trillion TB RAM</p>
                    <p>Gazillion Trillion TB Storage</p>
                    <div class="card-actions justify-end">
                        <button class="btn btn-neutral btn-outline btn-xs">Edit</button>
                        <button class="btn btn-neutral btn-outline btn-xs">Disconnect</button>
                    </div>
                  </div>
                </div>

                <form>
                <div class="flex flex-row gap-6">
                    <fieldset class="fieldset basis-2/3">
                        <legend class="fieldset-legend">"Server Address"</legend>
                        <input type="text" name="server-name" class="input w-full input-md"/>
                        <label for="server-name" class="label">"Server Name"</label>
                    </fieldset>

                    <fieldset class="fieldset basis-1/3">
                        <legend class="fieldset-legend">"Server Port"</legend>
                        <input type="text" name="server-short-code" class="input input-md"/>
                        <label for="server-short-code" class="label">"Server Short Code"</label>
                    </fieldset>
                </div>
                <button class="btn btn-primary">Save</button>
                </form>
            </div>
    }
}
