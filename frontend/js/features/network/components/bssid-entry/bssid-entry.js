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
        this._timers = new Map();

        const styles = `
            :host {
                display: block;
                min-width: 0;
                container-type: inline-size;
                color: var(--color-text, inherit);
                font: inherit;
            }

            * {
                box-sizing: border-box;
            }

            [hidden] {
                display: none !important;
            }

            .full {
                display: grid;
                grid-template-columns: minmax(0, 1fr) auto;
                align-items: center;
                gap: 1rem;
                padding: .875rem 1rem;
                border: 1px solid var(--color-border, currentColor);
                border-radius: .5rem;
                background: var(--color-surface, transparent);
            }

            .properties {
                display: grid;
                grid-template-columns: repeat(2, minmax(0, 1fr));
                gap: .875rem;
                min-width: 0;
            }

            .property {
                display: grid;
                gap: .2rem;
                min-width: 0;
            }

            .label {
                color: var(--color-muted, currentColor);
                font-size: .75rem;
            }

            .value {
                display: flex;
                align-items: center;
                gap: .4rem;
                min-width: 0;
                font-size: .9rem;
            }

            .text {
                min-width: 0;
                overflow-wrap: anywhere;
            }

            .mac .text,
            .summary-mac {
                font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
                white-space: nowrap;
            }

            .badges {
                display: flex;
                flex-direction: column;
                align-items: stretch;
                gap: .4rem;
            }

            .badge {
                display: inline-flex;
                align-items: center;
                justify-content: space-between;
                gap: .55rem;
                padding: .3rem .55rem;
                border: 1px solid var(--color-border, currentColor);
                border-radius: 999px;
                background: var(--color-primary-subtle);
                font-size: .78rem;
                white-space: nowrap;
            }

            .summary {
                display: flex;
                align-items: center;
                flex-wrap: wrap;
                gap: .65rem;
                width: 100%;
                min-width: 0;
                padding: .2rem 0;
            }

            .summary-mac {
                font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
                white-space: nowrap;
            }

            .badges {
                display: flex;
                flex-direction: column;
                align-items: stretch;
                gap: .4rem;
            }

            .badge {
                display: inline-flex;
                align-items: center;
                justify-content: space-between;
                gap: .55rem;
                padding: .3rem .55rem;
                border: 1px solid var(--color-border, currentColor);
                border-radius: 999px;
                background: var(--color-primary-subtle);
                font-size: .78rem;
                white-space: nowrap;
            }

            .summary {
                display: flex;
                align-items: center;
                gap: .65rem;
                width: 100%;
                min-width: 0;
                overflow-x: auto;
                padding: .2rem 0;
                white-space: nowrap;
            }

            .summary-mac {
                display: inline-flex;
                align-items: center;
                gap: .35rem;
            }

            .summary-ssid {
                min-width: 0;
                overflow-wrap: anywhere;
            }

            .summary .badge {
                flex: 0 0 auto;
            }

            .tag {
                display: inline-block;
                padding: .25rem .5rem;
                border-radius: .3rem;
                background: var(--color-surface, transparent);
                font: .85rem ui-monospace, SFMono-Regular, Consolas, monospace;
            }

            button {
                display: inline-grid;
                place-items: center;
                flex: 0 0 auto;
                width: 2rem;
                height: 2rem;
                padding: 0;
                border: 0;
                border-radius: .35rem;
                background: transparent;
                color: var(--color-muted, currentColor);
                cursor: pointer;
                touch-action: manipulation;
            }

            button:hover {
                background: var(--color-surface-hover);
                color: var(--color-text, currentColor);
            }

            button:focus-visible {
                outline: 2px solid var(--color-accent, currentColor);
                outline-offset: 2px;
            }

            button.copied {
                background: var(--color-success-subtle);
                color: var(--color-success);
            }

            button svg {
                width: 1rem;
                height: 1rem;
                fill: none;
                stroke: currentColor;
                stroke-width: 1.8;
                stroke-linecap: round;
                stroke-linejoin: round;
            }

            .status {
                position: absolute;
                width: 1px;
                height: 1px;
                padding: 0;
                margin: -1px;
                overflow: hidden;
                clip: rect(0, 0, 0, 0);
                white-space: nowrap;
                border: 0;
            }

            @container (max-width: 38rem) {
                .properties {
                    grid-template-columns: minmax(0, 1fr);
                    gap: .65rem;
                }

                .full {
                    gap: .65rem;
                    padding: .75rem;
                }
            }

            @container (max-width: 23rem) {
                .full {
                    grid-template-columns: minmax(0, 1fr);
                }

                .badges {
                    flex-direction: row;
                    flex-wrap: wrap;
                }
            }
        `;

        const template = `
            <section class="full" aria-label="BSSID details">
                <div class="properties">
                    <div class="property mac">
                        <span class="label">MAC address</span>
                        <span class="value">
                            <span class="text" data-field="mac"></span>
                            <button type="button" data-copy="mac" aria-label="Copy MAC address">
                                <svg viewBox="0 0 24 24" aria-hidden="true">
                                    <rect x="8" y="8" width="12" height="12" rx="2"></rect>
                                    <path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"></path>
                                </svg>
                            </button>
                        </span>
                    </div>

                    <div class="property ssid">
                        <span class="label">SSID</span>
                        <span class="value">
                            <span class="text" data-field="ssid"></span>
                            <button type="button" data-copy="ssid" aria-label="Copy SSID">
                                <svg viewBox="0 0 24 24" aria-hidden="true">
                                    <rect x="8" y="8" width="12" height="12" rx="2"></rect>
                                    <path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"></path>
                                </svg>
                            </button>
                        </span>
                    </div>
                </div>

                <div class="badges">
                    <span class="badge">
                        <span data-field="band"></span>
                        <button type="button" data-copy="band" aria-label="Copy band">
                            <svg viewBox="0 0 24 24" aria-hidden="true">
                                <rect x="8" y="8" width="12" height="12" rx="2"></rect>
                                <path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"></path>
                            </svg>
                        </button>
                    </span>

                    <span class="badge">
                        <span data-field="frequency"></span>
                        <button type="button" data-copy="frequency" aria-label="Copy frequency">
                            <svg viewBox="0 0 24 24" aria-hidden="true">
                                <rect x="8" y="8" width="12" height="12" rx="2"></rect>
                                <path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"></path>
                            </svg>
                        </button>
                    </span>
                </div>
            </section>

            <div class="summary" aria-label="BSSID summary" hidden>
                <span class="summary-mac">
                    <span data-field="mac"></span>
                    <button type="button" data-copy="mac" aria-label="Copy MAC address">
                        <svg viewBox="0 0 24 24" aria-hidden="true">
                            <rect x="8" y="8" width="12" height="12" rx="2"></rect>
                            <path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"></path>
                        </svg>
                    </button>
                </span>
                <span class="summary-ssid" data-field="ssid"></span>
                <span class="badge"><span data-field="band"></span></span>
                <span class="badge"><span data-field="frequency"></span></span>
            </div>

            <span class="tag" data-field="mac" hidden></span>

            <span class="status" role="status" aria-live="polite"></span>
        `;

        const style = document.createElement("style");
        style.textContent = styles;

        this.shadowRoot.innerHTML = template;
        this.shadowRoot.prepend(style);

        this._status = this.shadowRoot.querySelector(".status");

        this.shadowRoot.addEventListener("click", event => {
            const button = event.target instanceof Element
                ? event.target.closest("button[data-copy]")
                : null;

            if (button) {
                this._copy(button);
            }
        });
    }

    connectedCallback() {
        this.render();
    }

    disconnectedCallback() {
        for (const timer of this._timers.values()) {
            clearTimeout(timer);
        }

        this._timers.clear();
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
        const values = {
            mac: data.mac ?? "—",
            ssid: typeof data.ssid === "string" && data.ssid.trim()
                ? data.ssid
                : "Hidden SSID",
            band: data.band ?? "Unknown band",
            frequency: Number.isFinite(data.frequency)
                ? data.frequency + " MHz"
                : "Unknown frequency"
        };

        for (const element of this.shadowRoot.querySelectorAll("[data-field]")) {
            element.textContent = values[element.dataset.field];
        }

        this.shadowRoot.querySelector(".full").hidden = this.view !== "full";
        this.shadowRoot.querySelector(".summary").hidden = this.view !== "summary";
        this.shadowRoot.querySelector(".tag").hidden = this.view !== "tag";
    }

    async _copy(button) {
        const field = button.dataset.copy;
        const data = this._bssid ?? {};
        const value = field === "frequency" && Number.isFinite(data.frequency)
            ? data.frequency + " MHz"
            : data[field];

        if (value === undefined || value === null || value === "") {
            return;
        }

        try {
            await navigator.clipboard.writeText(String(value));

            if (!this.isConnected) {
                return;
            }

            const previous = this._timers.get(button);
            if (previous) {
                clearTimeout(previous);
            }

            const accessibleField = field === "mac" ? "MAC address" : field;
            button.classList.add("copied");
            button.setAttribute("aria-label", "Copied " + accessibleField);
            button.innerHTML = `
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="m5 12 4 4L19 6"></path>
                </svg>
            `;

            this._status.textContent = field + " copied";

            this._timers.set(button, setTimeout(() => {
                button.classList.remove("copied");
                button.setAttribute("aria-label", "Copy " + accessibleField);
                button.innerHTML = `
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                        <rect x="8" y="8" width="12" height="12" rx="2"></rect>
                        <path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"></path>
                    </svg>
                `;
                this._timers.delete(button);
            }, 2000));
        } catch (error) {
            this._status.textContent = "Could not copy " + field;
            console.warn("Could not copy BSSID value to the clipboard.", error);
        }
    }
}

customElements.define("bssid-entry", BssidEntry);
