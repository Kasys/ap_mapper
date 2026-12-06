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

        const styles = \`
            :host {
                display: block;
                min-width: 0;
                container-type: inline-size;
                color: var(--wa-color-text-normal, inherit);
                font: inherit;
            }

            * {
                box-sizing: border-box;
            }

            [hidden] {
                display: none !important;
            }

            wa-card {
                width: 100%;
            }

            .full-content {
                display: grid;
                grid-template-columns: minmax(0, 1fr) auto;
                align-items: center;
                gap: var(--wa-space-l);
                min-width: 0;
            }

            .properties {
                display: grid;
                grid-template-columns: repeat(2, minmax(0, 1fr));
                gap: var(--wa-space-l);
                min-width: 0;
            }

            .property {
                display: grid;
                gap: var(--wa-space-2xs);
                min-width: 0;
            }

            .label {
                color: var(--wa-color-text-quiet);
                font-size: var(--wa-font-size-xs);
            }

            .value {
                display: flex;
                align-items: center;
                gap: var(--wa-space-xs);
                min-width: 0;
            }

            .value code,
            .summary-mac {
                font-family: var(--wa-font-family-code, monospace);
                white-space: nowrap;
            }

            .value code {
                min-width: 0;
                overflow-wrap: anywhere;
            }

            .badges {
                display: flex;
                flex-direction: column;
                align-items: flex-start;
                gap: var(--wa-space-xs);
            }

            wa-badge {
                font-size: var(--wa-font-size-s);
            }

            .summary {
                display: flex;
                align-items: center;
                flex-wrap: wrap;
                gap: var(--wa-space-m);
                min-width: 0;
            }

            .summary-mac {
                display: inline-flex;
                align-items: center;
                gap: var(--wa-space-xs);
            }

            .summary-ssid {
                min-width: 0;
                overflow-wrap: anywhere;
            }

            .tag {
                display: inline-block;
                font-family: var(--wa-font-family-code, monospace);
            }

            @container (max-width: 38rem) {
                .properties {
                    grid-template-columns: minmax(0, 1fr);
                    gap: var(--wa-space-m);
                }
            }

            @container (max-width: 23rem) {
                .full-content {
                    grid-template-columns: minmax(0, 1fr);
                    gap: var(--wa-space-m);
                }

                .badges {
                    flex-direction: row;
                    flex-wrap: wrap;
                }
            }
        \`;

        const template = \`
            <wa-card class="full" aria-label="BSSID details">
                <div class="full-content">
                    <div class="properties">
                        <section class="property">
                            <span class="label">MAC address</span>
                            <span class="value">
                                <code data-field="mac"></code>
                                <wa-copy-button data-copy="mac"
                                    copy-label="Copy MAC address"
                                    success-label="MAC address copied"
                                    error-label="Could not copy MAC address"
                                    feedback-duration="2000"
                                    tooltip="full">
                                </wa-copy-button>
                            </span>
                        </section>

                        <section class="property">
                            <span class="label">SSID</span>
                            <span class="value">
                                <span class="summary-ssid" data-field="ssid"></span>
                                <wa-copy-button data-copy="ssid"
                                    copy-label="Copy SSID"
                                    success-label="SSID copied"
                                    error-label="Could not copy SSID"
                                    feedback-duration="2000"
                                    tooltip="full">
                                </wa-copy-button>
                            </span>
                        </section>
                    </div>

                    <div class="badges">
                        <wa-badge variant="brand" pill>
                            <span data-field="band"></span>
                            <wa-copy-button slot="end" data-copy="band"
                                copy-label="Copy band"
                                success-label="Band copied"
                                error-label="Could not copy band"
                                feedback-duration="2000"
                                tooltip="full">
                            </wa-copy-button>
                        </wa-badge>

                        <wa-badge variant="neutral" pill>
                            <span data-field="frequency"></span>
                            <wa-copy-button slot="end" data-copy="frequency"
                                copy-label="Copy frequency"
                                success-label="Frequency copied"
                                error-label="Could not copy frequency"
                                feedback-duration="2000"
                                tooltip="full">
                            </wa-copy-button>
                        </wa-badge>
                    </div>
                </div>
            </wa-card>

            <div class="summary" aria-label="BSSID summary" hidden>
                <span class="summary-mac">
                    <code data-field="mac"></code>
                    <wa-copy-button data-copy="mac"
                        copy-label="Copy MAC address"
                        success-label="MAC address copied"
                        error-label="Could not copy MAC address"
                        feedback-duration="2000"
                        tooltip="full">
                    </wa-copy-button>
                </span>
                <span class="summary-ssid" data-field="ssid"></span>
                <wa-badge variant="brand" pill data-field="band-badge"></wa-badge>
                <wa-badge variant="neutral" pill data-field="frequency-badge"></wa-badge>
            </div>

            <code class="tag" data-field="mac" hidden></code>
        \`;

        const style = document.createElement("style");
        style.textContent = styles;

        this.shadowRoot.innerHTML = template;
        this.shadowRoot.prepend(style);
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
        if (!this.shadowRoot) {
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

        for (const element of this.shadowRoot.querySelectorAll("[data-field]")) {
            const field = element.dataset.field;
            if (field in values) {
                element.textContent = values[field];
            }
        }

        this.shadowRoot.querySelector('[data-field="band-badge"]').textContent = values.band;
        this.shadowRoot.querySelector('[data-field="frequency-badge"]').textContent = values.frequency;

        const copyValues = {
            mac: hasMac ? data.mac : "",
            ssid: hasSsid ? data.ssid : "",
            band: hasBand ? data.band : "",
            frequency: hasFrequency ? values.frequency : ""
        };

        for (const button of this.shadowRoot.querySelectorAll("wa-copy-button[data-copy]")) {
            const value = copyValues[button.dataset.copy];
            button.value = value;
            button.disabled = value === "";
        }

        this.shadowRoot.querySelector(".full").hidden = this.view !== "full";
        this.shadowRoot.querySelector(".summary").hidden = this.view !== "summary";
        this.shadowRoot.querySelector(".tag").hidden = this.view !== "tag";
    }
}

customElements.define("bssid-entry", BssidEntry);
