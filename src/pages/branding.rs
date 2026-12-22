use leptos::prelude::*;
use leptos_fluent::move_tr;

#[component]
pub fn ConfigBranding() -> impl IntoView {

    view! {
            <div class="grid grid-cols-1 md:grid-cols-1 gap-6">
            
                <fieldset class="fieldset">
                    <legend class="fieldset-legend">"Full Server Name"</legend>
                    <input type="text" name="server-name" class="input w-full input-md"/>
                    <label for="server-name" class="label">"Server Name"</label>
                </fieldset>

                <fieldset class="fieldset">
                  <legend class="fieldset-legend">"Server Description"</legend>
                  <textarea class="textarea h-24" placeholder="Short Description"></textarea>
                  <div class="label">Optional</div>
                </fieldset>

                <div>
                    <div class="avatar">
                        <div class="w-24 rounded">
                            <img alt="Server Icon" src="https://img.daisyui.com/images/profile/demo/batperson@192.webp" />
                        </div>
                    </div>

                    <fieldset class="fieldset">
                        <legend class="fieldset-legend">"Server Icon"</legend>
                        <input type="file" id="server-icon" name="server-icon" class="file-input" />
                        <label for="server-icon" class="label">Max size 2MB</label>
                    </fieldset>
                </div>

                <div>
                    <div class="w-[500px] h-[250px]">
                        <img alt="Server Background" src="https://picsum.photos/id/10/500/250" class="w-[500px] h-[250px] object-cover rounded-lg"/>
                    </div>

                    <fieldset class="fieldset">
                      <legend class="fieldset-legend">"Server Background"</legend>
                      <input type="file" id="server-background" name="server-background" class="file-input" />
                      <label for="server-background" class="label">Max size 2MB</label>
                    </fieldset>
                </div>

                <fieldset class="fieldset">
                  <legend class="fieldset-legend">"Server Color"</legend>
                  <select class="select" name="server-color">
                    <option disabled selected>Pick a Color</option>
                    <option value="release">"Release"</option>
                    <option value="beta">"Beta"</option>
                    <option value="alpha">"Alpha"</option>
                  </select>
                  <label for="server-color" class="label">Optional</label>
                </fieldset>

            </div>
    }
}
