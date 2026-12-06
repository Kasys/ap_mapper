import "/vendor/webawesome/dist-cdn/components/card/card.js";
import "/vendor/webawesome/dist-cdn/components/badge/badge.js";
import "/vendor/webawesome/dist-cdn/components/copy-button/copy-button.js";

// German WLAN allocations. The 5 GHz band consists of two separate ranges.
const FREQUENCY_BANDS = {
    "2.4ghz": { hue: "blue", ranges: [[2400, 2483.5]] },
    "5ghz": { hue: "green", ranges: [[5150, 5350], [5470, 5725]] },
    "6ghz": { hue: "purple", ranges: [[5945, 6425]] }
};

function getFrequencyBand(band) {
    if (typeof band !== "string") {
        return null;
    }

    return FREQUENCY_BANDS[band.toLowerCase().replace(/\s+/g, "")] ?? null;
}

function getFrequencyColor(frequency, band) {
    if (!band || !Number.isFinite(frequency)) {
        return null;
    }

    const totalBandwidth = band.ranges.reduce(
        (total, [min, max]) => total + max - min,
        0
    );
    let offset = 0;
    let position = null;

    for (const [min, max] of band.ranges) {
        if (frequency >= min && frequency <= max) {
            position = (offset + frequency - min) / totalBandwidth;
            break;
        }

        offset += max - min;
    }

    if (position === null) {
        return null;
    }
    const lowerTint = position <= 0.5 ? 20 : 30;
    const upperTint = position <= 0.5 ? 30 : 40;
    const blend = position <= 0.5 ? position * 200 : (position - 0.5) * 200;
    const darkLowerTint = 100 - lowerTint;
    const darkUpperTint = 100 - upperTint;

    return `color-mix(
        in srgb,
        light-dark(var(--wa-color-${band.hue}-${lowerTint}), var(--wa-color-${band.hue}-${darkLowerTint})) ${100 - blend}%,
        light-dark(var(--wa-color-${band.hue}-${upperTint}), var(--wa-color-${band.hue}-${darkUpperTint})) ${blend}%
    )`;
}

/**
 * Presentational BSSID Web Component.
 * @property {{mac: string, ssid: string, band: string, frequency: number} | null} bssid
 * @property {boolean} stale - Whether the entry is marked as stale.
 * @attribute view - "full" (default when absent), "summary", or "tag".
 * @attribute stale - Mutes the entry and overlays a red tint that fills the card over 10 seconds.
 * Frequency is in MHz. An empty SSID is displayed as "Hidden SSID".
 */
class BssidEntry extends HTMLElement {
    static observedAttributes = ["view"];

    constructor() {
        super();
        this.attachShadow({ mode: "open" });
        this._bssid = null;

        this.shadowRoot.innerHTML = `
            <link rel="stylesheet" href="/vendor/webawesome/dist-cdn/styles/utilities.css">
            <style>
                :host { display: block; container-type: inline-size; }
                :host([view="tag"]) { display: inline-block; }
                :host([view="tag"]) wa-card { width: max-content; max-width: 100%; }

                wa-card {
                    position: relative;
                }

                wa-card::after {
                    content: "";
                    position: absolute;
                    inset: var(--wa-panel-border-width);
                    border-radius: calc(var(--wa-panel-border-radius) - var(--wa-panel-border-width));
                    background: color-mix(in srgb, var(--wa-color-danger-fill-loud) 18%, transparent);
                    pointer-events: none;
                    clip-path: inset(0 100% 0 0 round calc(var(--wa-panel-border-radius) - var(--wa-panel-border-width)));
                    transition: none;
                }

                :host([stale]) wa-card::after {
                    clip-path: inset(0 0 0 0 round calc(var(--wa-panel-border-radius) - var(--wa-panel-border-width)));
                    transition: clip-path 10s linear;
                }

                :host([stale]) .content {
                    opacity: 0.65;
                }

                @media (prefers-reduced-motion: reduce) {
                    :host([stale]) wa-card::after {
                        transition-duration: 0s;
                    }
                }

                dl { margin: 0; }
                dd { margin: 0; }

                :host(:not([view])) .content,
                :host([view="full"]) .content {
                    display: grid;
                    grid-template-columns: minmax(0, 1fr) auto;
                    grid-template-areas: "mac badges" "ssid badges";
                    align-items: center;
                    gap: var(--wa-space-l);
                }

                :host(:not([view])) [data-role="mac"],
                :host([view="full"]) [data-role="mac"] {
                    grid-area: mac;
                }

                :host(:not([view])) [data-role="ssid"],
                :host([view="full"]) [data-role="ssid"] {
                    grid-area: ssid;
                }

                :host(:not([view])) [data-role="badges"],
                :host([view="full"]) [data-role="badges"] {
                    grid-area: badges;
                    flex-direction: column;
                }

                :host([view="summary"]) .content {
                    display: grid;
                    grid-template-columns: minmax(0, 1fr) auto auto;
                    grid-template-areas: "ssid mac badges";
                    align-items: center;
                    gap: var(--wa-space-s);
                }

                :host([view="summary"]) [data-role="ssid"] {
                    grid-area: ssid;
                    min-width: 0;
                }

                :host([view="summary"]) [data-role="mac"] {
                    grid-area: mac;
                }

                :host([view="summary"]) [data-role="badges"] {
                    grid-area: badges;
                    flex-wrap: nowrap;
                }

                :host([view="summary"]) .label { display: none; }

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

                :host([view="summary"]) wa-card {
                    --spacing: 0;
                }

                :host([view="summary"]) wa-card::part(body) {
                    padding-block: 0;
                    padding-inline: var(--wa-space-s);
                }

                :host([view="tag"]) wa-card {
                    --spacing: var(--wa-space-s);
                }

                @container (max-width: 36rem) {
                    :host(:not([view])) .content,
                    :host([view="full"]) .content {
                        grid-template-columns: minmax(0, 1fr);
                        grid-template-areas: "mac" "ssid" "badges";
                    }

                    :host(:not([view])) [data-role="badges"],
                    :host([view="full"]) [data-role="badges"] {
                        flex-direction: row;
                        flex-wrap: wrap;
                    }
                }
            </style>

            <wa-card aria-label="BSSID details">
                <dl class="content">
                    <div class="wa-stack wa-gap-2xs" data-role="mac">
                        <dt class="label wa-caption-xs">MAC address</dt>
                        <dd class="value wa-cluster wa-gap-xs">
                            <code data-field="mac"></code>
                            <wa-copy-button
                                data-copy="mac"
                                copy-label="Copy MAC address"
                                success-label="MAC address copied"
                                error-label="Could not copy mac address"
                                feedback-duration="2000"
                                tooltip="full"
                                data-copy-control="mac"
                            ></wa-copy-button>
                        </dd>
                    </div>

                    <div class="wa-stack wa-gap-2xs" data-role="ssid">
                        <dt class="label wa-caption-xs">SSID</dt>
                        <dd class="value wa-cluster wa-gap-xs">
                            <span data-field="ssid"></span>
                            <wa-copy-button
                                data-copy="ssid"
                                copy-label="Copy SSID"
                                success-label="SSID copied"
                                error-label="Could not copy ssid"
                                feedback-duration="2000"
                                tooltip="full"
                                data-copy-control="ssid"
                            ></wa-copy-button>
                        </dd>
                    </div>

                    <div class="wa-cluster wa-gap-xs" data-role="badges">
                        <dt class="wa-visually-hidden">Band</dt>
                        <dd>
                            <wa-badge class="wa-font-size-s" variant="brand" pill data-role="band-badge">
                                <span data-field="band"></span>
                                <wa-copy-button
                                    slot="end"
                                    data-copy="band"
                                    copy-label="Copy band"
                                    success-label="Band copied"
                                    error-label="Could not copy band"
                                    feedback-duration="2000"
                                    tooltip="full"
                                    data-copy-control="band"
                                ></wa-copy-button>
                            </wa-badge>
                        </dd>

                        <dt class="wa-visually-hidden">Frequency</dt>
                        <dd>
                            <wa-badge class="wa-font-size-s" variant="neutral" pill data-role="frequency-badge">
                                <span data-field="frequency"></span>
                                <wa-copy-button
                                    slot="end"
                                    data-copy="frequency"
                                    copy-label="Copy frequency"
                                    success-label="Frequency copied"
                                    error-label="Could not copy frequency"
                                    feedback-duration="2000"
                                    tooltip="full"
                                    data-copy-control="frequency"
                                ></wa-copy-button>
                            </wa-badge>
                        </dd>
                    </div>
                </dl>
            </wa-card>
        `;

        this._cardElement = this.shadowRoot.querySelector("wa-card");
        this._fieldElements = {
            mac: this.shadowRoot.querySelector('[data-field="mac"]'),
            ssid: this.shadowRoot.querySelector('[data-field="ssid"]'),
            band: this.shadowRoot.querySelector('[data-field="band"]'),
            frequency: this.shadowRoot.querySelector('[data-field="frequency"]')
        };
        this._bandBadge = this.shadowRoot.querySelector('[data-role="band-badge"]');
        this._frequencyBadge = this.shadowRoot.querySelector('[data-role="frequency-badge"]');
        this._copyButtons = [...this.shadowRoot.querySelectorAll("wa-copy-button")];
    }

    attributeChangedCallback(name, oldValue, newValue) {
        if (name === "view" && oldValue !== newValue && newValue !== null &&
            !["full", "summary", "tag"].includes(newValue)) {
            this.setAttribute("view", "full");
        }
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

    get stale() {
        return this.hasAttribute("stale");
    }

    set stale(value) {
        this.toggleAttribute("stale", Boolean(value));
    }

    render() {
        this._cardElement.setAttribute(
            "appearance",
            "outlined"
        );

        const data = this._bssid ?? {};
        const hasMac = typeof data.mac === "string" && data.mac.trim().length > 0;
        const hasSsid = typeof data.ssid === "string" && data.ssid.trim().length > 0;
        const hasBand = typeof data.band === "string" && data.band.trim().length > 0;
        const hasFrequency = Number.isFinite(data.frequency);
        const frequencyBand = getFrequencyBand(data.band);

        const values = {
            mac: hasMac ? data.mac : "—",
            ssid: hasSsid ? data.ssid : "Hidden SSID",
            band: hasBand ? data.band : "Unknown band",
            frequency: hasFrequency ? data.frequency + " MHz" : "Unknown frequency"
        };

        for (const [field, element] of Object.entries(this._fieldElements)) {
            element.textContent = values[field];
        }

        if (frequencyBand) {
            this._bandBadge.style.setProperty(
                "--wa-color-fill-loud",
                `light-dark(var(--wa-color-${frequencyBand.hue}-30), var(--wa-color-${frequencyBand.hue}-70))`
            );
            this._bandBadge.style.setProperty(
                "--wa-color-on-loud",
                `light-dark(var(--wa-color-${frequencyBand.hue}-95), var(--wa-color-${frequencyBand.hue}-10))`
            );
        } else {
            this._bandBadge.style.removeProperty("--wa-color-fill-loud");
            this._bandBadge.style.removeProperty("--wa-color-on-loud");
        }

        const frequencyColor = getFrequencyColor(data.frequency, frequencyBand);
        if (frequencyColor) {
            this._frequencyBadge.style.setProperty("--wa-color-fill-loud", frequencyColor);
            this._frequencyBadge.style.setProperty(
                "--wa-color-on-loud",
                `light-dark(var(--wa-color-${frequencyBand.hue}-95), var(--wa-color-${frequencyBand.hue}-10))`
            );
        } else {
            this._frequencyBadge.style.removeProperty("--wa-color-fill-loud");
            this._frequencyBadge.style.removeProperty("--wa-color-on-loud");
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
