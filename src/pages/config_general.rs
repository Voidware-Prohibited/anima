use leptos::prelude::*;
use leptos_fluent::move_tr;

#[component]
pub fn ConfigGeneral() -> impl IntoView {

    view! {
            <div class="grid grid-cols-1 md:grid-cols-1 gap-6">

                <div class="inline-grid *:[grid-area:1/1]">
                  <div class="status status-error animate-ping"></div>
                  <div class="status status-error"></div>
                </div> Server is down

                <div aria-label="warning" class="status status-success"></div>Unread messages

                <form>
                <div class="flex flex-row gap-6">
                    <fieldset class="fieldset basis-2/3">
                        <legend class="fieldset-legend">"Server Name"</legend>
                        <input type="text" name="server-name" class="input w-full input-md"/>
                        <label for="server-name" class="label">"Server Name"</label>
                    </fieldset>

                    <fieldset class="fieldset basis-1/3">
                        <legend class="fieldset-legend">"Server Short Code"</legend>
                        <input type="text" name="server-short-code" class="input input-md"/>
                        <label for="server-short-code" class="label">"Server Short Code"</label>
                    </fieldset>
                </div>

                <button class="btn btn-outline btn-secondary">Secondary</button>
                <button class="btn btn-primary">Save</button>

                <div class="flex flex-row gap-6 w-full">
                    <fieldset class="fieldset basis-1/2">
                      <legend class="fieldset-legend">"Server Location"</legend>
                      <select class="select" name="server-location">
                        <option disabled selected>Pick a Location</option>
                        <option value="sjo">"SJO"</option>
                        <option value="lax">"LAX"</option>
                        <option value="sea">"SEA"</option>
                      </select>
                      <label for="server-location" class="label">Optional</label>
                    </fieldset>

                    <fieldset class="fieldset basis-1/2">
                      <legend class="fieldset-legend">"Server Locales"</legend>
                      <select class="select" name="server-locales">
                        <option disabled selected>Select Locales</option>
                        <option value="en-us">"en-US"</option>
                        <option value="es-mx">"es-MX"</option>
                        <option value="en-uk">"en-UK"</option>
                      </select>
                      <label for="server-locales" class="label">Optional</label>
                    </fieldset>
                </div>

                <div class="flex flex-row gap-6 w-full">
                    <fieldset class="fieldset basis-1/2">
                      <legend class="fieldset-legend">"Visibility"</legend>
                      <select class="select" name="server-visibility">
                        <option disabled selected>Pick a Visiblity</option>
                        <option value="public">"Public"</option>
                        <option value="private">"Private"</option>
                        <option value="unlisted">"Unlisted"</option>
                      </select>
                      <label for="server-visibility" class="label">Optional</label>
                    </fieldset>

                    <fieldset class="fieldset basis-1/2">
                      <legend class="fieldset-legend">"Phase"</legend>
                      <select class="select" name="server-phase">
                        <option disabled selected>Pick a Phase</option>
                        <option value="release">"Release"</option>
                        <option value="beta">"Beta"</option>
                        <option value="alpha">"Alpha"</option>
                      </select>
                      <label for="server-phase" class="label">Optional</label>
                    </fieldset>
                </div>

                <div class="flex flex-row gap-6 w-full">
                    <fieldset class="fieldset basis-1/2">
                      <legend class="fieldset-legend">"ESRB Rating"</legend>
                      <select class="select" name="server-esrb">
                        <option disabled selected>Pick a Phase</option>
                        <option value="release">"Release"</option>
                        <option value="beta">"Beta"</option>
                        <option value="alpha">"Alpha"</option>
                      </select>
                      <label for="server-esrb" class="label">Optional</label>
                    </fieldset>

                    <fieldset class="fieldset basis-1/2">
                      <legend class="fieldset-legend">"PEGI Rating"</legend>
                      <select class="select" name="server-pegi">
                        <option disabled selected>Pick a Phase</option>
                        <option value="release">"Release"</option>
                        <option value="beta">"Beta"</option>
                        <option value="alpha">"Alpha"</option>
                      </select>
                      <label for="server-pegi" class="label">Optional</label>
                    </fieldset>
                </div>
                </form>
                <button class="btn btn-outline btn-secondary">Cancel</button>
                <button class="btn btn-primary">Save All</button>
            </div>
    }
}
