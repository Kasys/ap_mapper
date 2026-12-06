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

        const styles = `
            :host {
                display: block;
                min-width: 0;
                color: var(--wa-color-text-normal, inherit);
                font: inherit;
            }

            [hidden] {
                display: none !important;
            }

            wa-card {
                width: 100%;
            }

            .value code,
            .summary-ssid {
                min-width: 0;
                overflow-wrap: anywhere;
            }

            wa-badge {
                font-size: var(--wa-font-size-s);
            }
        `;

        const template = `
            <wa-card class="full" aria-label="BSSID details">
                <div class="full-content wa-flank wa-flank:end wa-gap-l">
                    <div class="properties wa-grid wa-gap-l" style="--min-column-size: 28ch;">
                        <section class="property wa-stack wa-gap-2xs">
                            <span class="label wa-caption-m wa-color-text-quiet">MAC address</span>
                            <span class="value wa-cluster wa-gap-xs">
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

                        <section class="property wa-stack wa-gap-2xs">
                            <span class="label wa-caption-m wa-color-text-quiet">SSID</span>
                            <span class="value wa-cluster wa-gap-xs">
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

                    <div class="badges wa-stack wa-gap-xs wa-align-items-start">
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

            <div class="summary wa-cluster wa-gap-m" aria-label="BSSID summary" hidden>
                <span class="summary-mac wa-cluster wa-gap-xs wa-flex-nowrap">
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
        `;

        const style = document.createElement("style");
        style.textContent = styles;

        const utilities = document.createElement("link");
        utilities.rel = "stylesheet";
        utilities.href = "/vendor/webawesome/dist-cdn/styles/utilities.css";

        this.shadowRoot.innerHTML = template;
        this.shadowRoot.prepend(utilities, style);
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
