import "./features/network/components/bssid-entry/bssid-entry.js";

const themeSelect = document.querySelector("#theme-select");
const root = document.documentElement;

themeSelect.addEventListener("change", () => {
    if (themeSelect.value === "system") {
        delete root.dataset.theme;
        return;
    }

    root.dataset.theme = themeSelect.value;
});

const playground = document.querySelector("#playground");
playground.innerHTML = `
    <div class="component-examples">
        <h3>Full view</h3>
        <bssid-entry id="bssid-full"></bssid-entry>

        <h3>Full view at a narrower width</h3>
        <div style="max-width: 34rem">
            <bssid-entry id="bssid-narrow"></bssid-entry>
        </div>

        <h3>Summary view</h3>
        <bssid-entry id="bssid-summary" view="summary"></bssid-entry>

        <h3>Tag view</h3>
        <bssid-entry id="bssid-tag" view="tag"></bssid-entry>

        <h3>Hidden SSID</h3>
        <bssid-entry id="bssid-hidden" view="summary"></bssid-entry>
    </div>
`;

const example = {
    mac: "02:00:00:00:00:01",
    ssid: "AP Mapper Lab",
    band: "2.4 GHz",
    frequency: 2412
};

for (const id of ["bssid-full", "bssid-narrow", "bssid-summary", "bssid-tag"]) {
    document.querySelector("#" + id).bssid = example;
}

document.querySelector("#bssid-hidden").bssid = {
    ...example,
    mac: "02:00:00:00:00:02",
    ssid: ""
};
