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
    constructor() {
        super();
        this.attachShadow({ mode: "open" });
        this._bssid = null;

        this.shadowRoot.innerHTML = `
            <style>
                :host { display: block; container-type: inline-size; }

                :host(:not([view="summary"]):not([view="tag"])) .content {
                    display: grid;
                    grid-template-columns: minmax(0, 1fr) auto;
                    grid-template-areas: "mac badges" "ssid badges";
                    align-items: center;
                }

                :host(:not([view="summary"]):not([view="tag"])) [data-role="mac"] {
                    grid-area: mac;
                }

                :host(:not([view="summary"]):not([view="tag"])) [data-role="ssid"] {
                    grid-area: ssid;
                }

                :host(:not([view="summary"]):not([view="tag"])) [data-role="badges"] {
                    grid-area: badges;
                }

                :host([view="summary"]) .label { display: none; }

                :host([view="summary"]) [data-role="mac"],
                :host([view="summary"]) [data-role="ssid"],
                :host([view="summary"]) [data-role="badges"] {
                    flex-direction: row;
                }

                :host([view="summary"]) [data-role="badges"] {
                    flex-wrap: wrap;
                }

                :host([view="summary"]) [data-role="ssid"] [data-copy-control],
                :host([view="summary"]) [data-role="badges"] [data-copy-control] {
                    display: none;
                }

                :host([view="tag"]) [data-role="ssid"],
                :host([view="tag"]) [data-role="badges"],
                :host([view="tag"]) [data-role="mac"] .label,
                :host([view="tag"]) [data-role="mac"] [data-copy-control] {
                    display: none;
                }

                :host([view="summary"]) wa-card,
                :host([view="tag"]) wa-card {
                    --spacing: var(--wa-space-s);
                }

                @container (max-width: 36rem) {
                    :host(:not([view="summary"]):not([view="tag"])) .content {
                        grid-template-columns: minmax(0, 1fr);
                        grid-template-areas: "mac" "ssid" "badges";
                    }

                    :host(:not([view="summary"]):not([view="tag"])) [data-role="badges"] {
                        flex-direction: row;
                        flex-wrap: wrap;
                    }
                }
            </style>
            <wa-card aria-label="BSSID details">
                <div class="content wa-cluster wa-gap-l"></div>
            </wa-card>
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
            const property = document.createElement("div");
            property.className = "wa-stack wa-gap-2xs";
            property.dataset.role = field;

            const caption = document.createElement("span");
            caption.className = "label wa-caption-xs";
            caption.textContent = label;

            const valueRow = document.createElement("span");
            valueRow.className = "value wa-cluster wa-gap-xs";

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

        const content = this.shadowRoot.querySelector(".content");
        const badges = document.createElement("div");
        badges.className = "wa-stack wa-gap-xs wa-align-items-start";
        badges.dataset.role = "badges";

        content.append(this._mac, this._ssid, badges);
        badges.append(this._band, this._frequency);

        this._fieldElements = Object.fromEntries(
            [...this.shadowRoot.querySelectorAll("[data-field]")]
                .map(element => [element.dataset.field, element])
        );
        this._copyButtons = [...this.shadowRoot.querySelectorAll("wa-copy-button")];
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
        if (!this._fieldElements) return;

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
    }
}

customElements.define("bssid-entry", BssidEntry);
