import "/vendor/webawesome/dist-cdn/components/card/card.js";
import "/vendor/webawesome/dist-cdn/components/badge/badge.js";
import "/vendor/webawesome/dist-cdn/components/copy-button/copy-button.js";

/**
 * Presentational BSSID Web Component.
 * @property {{mac: string, ssid: string, band: string, frequency: number} | null} bssid
 * @attribute view - "full" (default), "summary", or "tag".
 * Frequency is in MHz. An empty SSID is displayed as "Hidden SSID".
 */
class BssidEntry extends HTMLElement {
    static observedAttributes = ["view"];

    constructor() {
        super();

        this.attachShadow({ mode: "open" });
        this._bssid = null;

        this.shadowRoot.innerHTML = `
            <div data-view="full" hidden>
                <wa-card aria-label="BSSID details">
                    <div class="wa-flank wa-flank:end wa-gap-l">
                        <div class="wa-grid wa-gap-l" style="--min-column-size: 28ch;"
                            data-layout="properties">
                        </div>
                        <div class="wa-stack wa-gap-xs wa-align-items-start"
                            data-layout="badges">
                        </div>
                    </div>
                </wa-card>
            </div>

            <div data-view="summary" hidden>
                <div class="wa-cluster wa-gap-m" aria-label="BSSID summary"
                    data-layout="summary">
                </div>
            </div>

            <div data-view="tag" hidden>
                <div data-layout="tag"></div>
            </div>
        `;

        const utilities = document.createElement("link");
        utilities.rel = "stylesheet";
        utilities.href = "/vendor/webawesome/dist-cdn/styles/utilities.css";
        this.shadowRoot.prepend(utilities);

        const createCopyButton = (field, label) => {
            const wrapper = document.createElement("span");
            const button = document.createElement("wa-copy-button");

            wrapper.dataset.copyControl = field;
            button.dataset.copy = field;
            button.setAttribute("copy-label", `Copy ${label}`);
            button.setAttribute("success-label", `${label} copied`);
            button.setAttribute("error-label", `Could not copy ${label.toLowerCase()}`);
            button.setAttribute("feedback-duration", "2000");
            button.setAttribute("tooltip", "full");

            wrapper.append(button);
            return wrapper;
        };

        const createProperty = (field, label, useCode = false) => {
            const property = document.createElement("section");
            property.className = "wa-stack wa-gap-2xs";

            const caption = document.createElement("span");
            caption.className = "wa-caption-xs";
            caption.textContent = label;

            const valueRow = document.createElement("span");
            valueRow.className = "wa-cluster wa-gap-xs";

            const value = document.createElement(useCode ? "code" : "span");
            value.dataset.field = field;

            valueRow.append(value, createCopyButton(field, label));
            property.append(caption, valueRow);

            return property;
        };

        this._mac = createProperty("mac", "MAC address", true);
        this._ssid = createProperty("ssid", "SSID");
        this._band = this.createBadge("band", "Band", "brand");
        this._frequency = this.createBadge("frequency", "Frequency", "neutral");
        this._bandCopyControl = this._band.querySelector("[data-copy-control]");
        this._frequencyCopyControl = this._frequency.querySelector("[data-copy-control]");

        this._layouts = {
            full: this.shadowRoot.querySelector('[data-view="full"]'),
            summary: this.shadowRoot.querySelector('[data-view="summary"]'),
            tag: this.shadowRoot.querySelector('[data-view="tag"]'),
            properties: this.shadowRoot.querySelector('[data-layout="properties"]'),
            badges: this.shadowRoot.querySelector('[data-layout="badges"]'),
            summaryContent: this.shadowRoot.querySelector('[data-layout="summary"]'),
            tagContent: this.shadowRoot.querySelector('[data-layout="tag"]')
        };

        this._fieldElements = {
            mac: this._mac.querySelector("[data-field]"),
            ssid: this._ssid.querySelector("[data-field]"),
            band: this._band.querySelector("[data-field]"),
            frequency: this._frequency.querySelector("[data-field]")
        };
        this._copyButtons = [
            ...this._mac.querySelectorAll("wa-copy-button"),
            ...this._ssid.querySelectorAll("wa-copy-button"),
            ...this._band.querySelectorAll("wa-copy-button"),
            ...this._frequency.querySelectorAll("wa-copy-button")
        ];
    }

    createBadge(field, label, variant) {
        const badge = document.createElement("wa-badge");
        badge.className = "wa-font-size-s";
        badge.setAttribute("variant", variant);
        badge.setAttribute("pill", "");

        const value = document.createElement("span");
        value.dataset.field = field;

        const copyControl = document.createElement("span");
        copyControl.slot = "end";
        copyControl.dataset.copyControl = field;

        const button = document.createElement("wa-copy-button");
        button.dataset.copy = field;
        button.setAttribute("copy-label", `Copy ${label.toLowerCase()}`);
        button.setAttribute("success-label", `${label} copied`);
        button.setAttribute("error-label", `Could not copy ${label.toLowerCase()}`);
        button.setAttribute("feedback-duration", "2000");
        button.setAttribute("tooltip", "full");

        copyControl.append(button);
        badge.append(value, copyControl);
        return badge;
    }

    connectedCallback() {
        this.render();
    }

    attributeChangedCallback(name, oldValue, newValue) {
        if (oldValue !== newValue) {
            this.render();
        }
    }

    get bssid() {
        return this._bssid;
    }

    set bssid(value) {
        this._bssid = value;
        this.render();
    }

    get view() {
        const value = this.getAttribute("view");
        return ["full", "summary", "tag"].includes(value) ? value : "full";
    }

    set view(value) {
        this.setAttribute("view", value);
    }

    render() {
        if (!this.shadowRoot || !this._layouts) {
            return;
        }

        const data = this._bssid ?? {};
        const hasMac = typeof data.mac === "string" && data.mac.trim().length > 0;
        const hasSsid = typeof data.ssid === "string" && data.ssid.trim().length > 0;
        const hasBand = typeof data.band === "string" && data.band.trim().length > 0;
        const hasFrequency = Number.isFinite(data.frequency);

        const values = {
            mac: hasMac ? data.mac : "—",
            ssid: hasSsid ? data.ssid : "Hidden SSID",
            band: hasBand ? data.band : "Unknown band",
            frequency: hasFrequency ? data.frequency + " MHz" : "Unknown frequency"
        };

        for (const [field, element] of Object.entries(this._fieldElements)) {
            element.textContent = values[field];
        }

        const copyValues = {
            mac: hasMac ? data.mac : "",
            ssid: hasSsid ? data.ssid : "",
            band: hasBand ? data.band : "",
            frequency: hasFrequency ? values.frequency : ""
        };

        for (const button of this._copyButtons) {
            const value = copyValues[button.dataset.copy];
            button.value = value;
            button.disabled = value === "";
        }

        const view = this.view;
        const full = view === "full";
        const summary = view === "summary";

        this._layouts.full.hidden = !full;
        this._layouts.summary.hidden = !summary;
        this._layouts.tag.hidden = view !== "tag";

        this._mac.className = full
            ? "wa-stack wa-gap-2xs"
            : "wa-cluster wa-gap-xs";
        this._ssid.className = this._mac.className;

        this._mac.querySelector(".wa-caption-xs").hidden = !full;
        this._ssid.querySelector(".wa-caption-xs").hidden = !full;

        this._mac.querySelector("[data-copy-control]").hidden = view === "tag";
        this._ssid.querySelector("[data-copy-control]").hidden = !full;
        if (full) {
            this._band.append(this._bandCopyControl);
            this._frequency.append(this._frequencyCopyControl);
        } else {
            this._bandCopyControl.remove();
            this._frequencyCopyControl.remove();
        }

        if (full) {
            this._layouts.properties.append(this._mac, this._ssid);
            this._layouts.badges.append(this._band, this._frequency);
        } else if (summary) {
            this._layouts.summaryContent.append(
                this._mac,
                this._ssid,
                this._band,
                this._frequency
            );
        } else {
            this._layouts.tagContent.append(this._mac);
        }
    }
}

customElements.define("bssid-entry", BssidEntry);
