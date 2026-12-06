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
            <link rel="stylesheet" href="/vendor/webawesome/dist-cdn/styles/utilities.css">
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
                <div class="content wa-cluster wa-gap-l">
                    <div class="wa-stack wa-gap-2xs" data-role="mac">
                        <span class="label wa-caption-xs">MAC address</span>
                        <span class="value wa-cluster wa-gap-xs">
                            <code data-field="mac"></code>
                            <span data-copy-control="mac">
                                <wa-copy-button
                                    data-copy="mac"
                                    copy-label="Copy MAC address"
                                    success-label="MAC address copied"
                                    error-label="Could not copy mac address"
                                    feedback-duration="2000"
                                    tooltip="full"
                                ></wa-copy-button>
                            </span>
                        </span>
                    </div>

                    <div class="wa-stack wa-gap-2xs" data-role="ssid">
                        <span class="label wa-caption-xs">SSID</span>
                        <span class="value wa-cluster wa-gap-xs">
                            <span data-field="ssid"></span>
                            <span data-copy-control="ssid">
                                <wa-copy-button
                                    data-copy="ssid"
                                    copy-label="Copy SSID"
                                    success-label="SSID copied"
                                    error-label="Could not copy ssid"
                                    feedback-duration="2000"
                                    tooltip="full"
                                ></wa-copy-button>
                            </span>
                        </span>
                    </div>

                    <div class="wa-stack wa-gap-xs wa-align-items-start" data-role="badges">
                        <wa-badge class="wa-font-size-s" variant="brand" pill>
                            <span data-field="band"></span>
                            <span slot="end" data-copy-control="band">
                                <wa-copy-button
                                    data-copy="band"
                                    copy-label="Copy band"
                                    success-label="Band copied"
                                    error-label="Could not copy band"
                                    feedback-duration="2000"
                                    tooltip="full"
                                ></wa-copy-button>
                            </span>
                        </wa-badge>

                        <wa-badge class="wa-font-size-s" variant="neutral" pill>
                            <span data-field="frequency"></span>
                            <span slot="end" data-copy-control="frequency">
                                <wa-copy-button
                                    data-copy="frequency"
                                    copy-label="Copy frequency"
                                    success-label="Frequency copied"
                                    error-label="Could not copy frequency"
                                    feedback-duration="2000"
                                    tooltip="full"
                                ></wa-copy-button>
                            </span>
                        </wa-badge>
                    </div>
                </div>
            </wa-card>
        `;

        this._fieldElements = {
            mac: this.shadowRoot.querySelector('[data-field="mac"]'),
            ssid: this.shadowRoot.querySelector('[data-field="ssid"]'),
            band: this.shadowRoot.querySelector('[data-field="band"]'),
            frequency: this.shadowRoot.querySelector('[data-field="frequency"]')
        };
        this._copyButtons = [...this.shadowRoot.querySelectorAll("wa-copy-button")];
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
