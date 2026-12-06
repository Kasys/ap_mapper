import "/vendor/webawesome/dist-cdn/components/badge/badge.js";
import "/vendor/webawesome/dist-cdn/components/callout/callout.js";
import "/vendor/webawesome/dist-cdn/components/scroller/scroller.js";
import "../bssid-entry/bssid-entry.js";

const RETENTION_MS = 10_000;

function getBand(frequencyMhz) {
    if (frequencyMhz >= 2400 && frequencyMhz <= 2483.5) return "2.4 GHz";
    if ((frequencyMhz >= 5150 && frequencyMhz <= 5350)
        || (frequencyMhz >= 5470 && frequencyMhz <= 5725)) return "5 GHz";
    if (frequencyMhz >= 5945 && frequencyMhz <= 6425) return "6 GHz";
    return null;
}

/**
 * Displays live Wi-Fi scan observations.
 *
 * Opens GET /api/scan while connected to the document and closes the
 * EventSource when disconnected. Scan snapshots are reconciled by BSSID MAC.
 * Entries remain visible for 10 seconds after their last successful sighting.
 *
 * @element bssid-list
 */
class BssidList extends HTMLElement {
    constructor() {
        super();
        this.attachShadow({ mode: "open" });

        this._source = null;
        this._expiryTimer = null;
        this._observations = new Map();
        this._hasReceivedSnapshot = false;

        this.shadowRoot.innerHTML = `
            <link rel="stylesheet" href="/vendor/webawesome/dist-cdn/styles/utilities.css">
            <style>
                :host {
                    display: block;
                    height: 100%;
                    min-height: 0;
                }

                .layout {
                    height: 100%;
                    min-height: 0;
                }

                wa-scroller.results {
                    flex: 1 1 auto;
                    height: auto;
                    min-height: 0;
                }

                .observation[stale] {
                    opacity: 0.65;
                }

                .observation[hidden],
                [hidden] {
                    display: none;
                }
            </style>

            <section class="wa-stack wa-gap-s layout" aria-label="Discovered BSSIDs">
                <header class="wa-cluster wa-gap-s wa-align-items-center">
                    <strong>Discovered BSSIDs</strong>
                    <wa-badge data-role="count" variant="neutral" pill>0</wa-badge>
                    <wa-badge data-role="adapter" variant="neutral" pill hidden></wa-badge>
                </header>

                <wa-callout data-role="status" variant="neutral" size="s">
                    Connecting to scanner…
                </wa-callout>

                <wa-scroller class="results" orientation="vertical">
                    <div class="wa-stack wa-gap-s" data-role="items">
                        <wa-callout data-role="empty" variant="neutral" size="s">
                            Waiting for the first scan result…
                        </wa-callout>
                    </div>
                </wa-scroller>
            </section>
        `;

        this._itemsElement = this.shadowRoot.querySelector('[data-role="items"]');
        this._countElement = this.shadowRoot.querySelector('[data-role="count"]');
        this._adapterElement = this.shadowRoot.querySelector('[data-role="adapter"]');
        this._statusElement = this.shadowRoot.querySelector('[data-role="status"]');
        this._emptyElement = this.shadowRoot.querySelector('[data-role="empty"]');
    }

    connectedCallback() {
        this._pruneExpired();
        this._connect();
        this._scheduleExpiry();
    }

    disconnectedCallback() {
        this._disconnect();
    }

    _connect() {
        if (this._source) return;

        this._setStatus("Connecting to scanner…", "neutral");

        try {
            this._source = new EventSource("/api/scan");
        } catch (error) {
            this._setStatus("Could not connect to the scanner.", "danger");
            console.error("Could not create scan event source.", error);
            return;
        }

        this._source.onopen = () => {
            this._setStatus("Connected to scanner.", "success");
        };

        this._source.onerror = () => {
            if (this._source?.readyState === EventSource.CLOSED) {
                this._setStatus("Scanner connection closed.", "danger");
            } else {
                this._setStatus("Scanner connection interrupted. Reconnecting…", "warning");
            }
        };

        this._source.addEventListener("scan_result", event => {
            this._handleScanResult(event);
        });

        this._source.addEventListener("scan_error", event => {
            this._handleScanError(event);
        });
    }

    _disconnect() {
        this._source?.close();
        this._source = null;

    }

    _handleScanResult(event) {
        let snapshot;

        try {
            snapshot = JSON.parse(event.data);
        } catch (error) {
            this._setStatus("Received invalid scan data.", "danger");
            console.error("Could not parse scan_result event.", error);
            return;
        }

        if (!snapshot || !Array.isArray(snapshot.bssids)) {
            this._setStatus("Received an invalid scan snapshot.", "danger");
            return;
        }

        this._pruneExpired();

        const now = performance.now();
        const seen = new Set();

        for (const observation of snapshot.bssids) {
            if (typeof observation?.bssid !== "string" || !observation.bssid.trim()) {
                continue;
            }

            const mac = observation.bssid.trim().toUpperCase();
            const key = mac;
            const frequencyMhz = Number.isFinite(observation.frequency)
                ? observation.frequency / 1000
                : NaN;
            const existing = this._observations.get(key);
            const data = {
                mac,
                ssid: typeof observation.ssid === "string" ? observation.ssid : "",
                band: Number.isFinite(frequencyMhz) ? getBand(frequencyMhz) : null,
                frequency: frequencyMhz
            };

            if (existing) {
                existing.entry.bssid = data;
                existing.lastSeen = now;
                existing.stale = false;
                existing.wrapper.removeAttribute("stale");
                existing.staleBadge.hidden = true;
            } else {
                const wrapper = document.createElement("div");
                wrapper.className = "wa-stack wa-gap-2xs observation";

                const entry = document.createElement("bssid-entry");
                entry.setAttribute("view", "summary");
                entry.bssid = data;

                const staleBadge = document.createElement("wa-badge");
                staleBadge.variant = "warning";
                staleBadge.pill = true;
                staleBadge.textContent = "Not seen recently";
                staleBadge.hidden = true;

                wrapper.append(entry, staleBadge);
                this._itemsElement.append(wrapper);

                this._observations.set(key, {
                    entry,
                    wrapper,
                    staleBadge,
                    lastSeen: now,
                    stale: false
                });
            }

            seen.add(key);
        }

        for (const [key, item] of this._observations) {
            if (!seen.has(key) && !item.stale) {
                item.stale = true;
                item.wrapper.setAttribute("stale", "");
                item.staleBadge.hidden = false;
            }
        }

        this._hasReceivedSnapshot = true;

        if (typeof snapshot.adapter?.name === "string" && snapshot.adapter.name.trim()) {
            this._adapterElement.textContent = snapshot.adapter.name;
            this._adapterElement.hidden = false;
        } else {
            this._adapterElement.hidden = true;
        }

        this._setStatus("", "neutral", true);
        this._renderCount();
        this._scheduleExpiry();
    }

    _handleScanError(event) {
        try {
            const payload = JSON.parse(event.data);
            const message = typeof payload?.message === "string"
                ? payload.message
                : "The scanner reported an error.";
            this._setStatus(message, "warning");
        } catch (error) {
            this._setStatus("The scanner reported an unreadable error.", "warning");
            console.error("Could not parse scan_error event.", error);
        }
    }

    _setStatus(message, variant, hidden = false) {
        this._statusElement.textContent = message;
        this._statusElement.variant = variant;
        this._statusElement.hidden = hidden || !message;
    }

    _renderCount() {
        this._countElement.textContent = String(this._observations.size);
        this._emptyElement.hidden = this._observations.size > 0;
        this._emptyElement.textContent = this._hasReceivedSnapshot
            ? "No BSSIDs are currently visible."
            : "Waiting for the first scan result…";
    }

    _pruneExpired() {
        const now = performance.now();

        for (const [key, item] of this._observations) {
            if (now - item.lastSeen >= RETENTION_MS) {
                item.wrapper.remove();
                this._observations.delete(key);
            }
        }

        this._renderCount();
    }

    _scheduleExpiry() {
        clearTimeout(this._expiryTimer);
        this._expiryTimer = null;

        if (this._observations.size === 0) return;

        const nextExpiry = Math.min(
            ...[...this._observations.values()].map(item => item.lastSeen + RETENTION_MS)
        );
        const delay = Math.max(0, nextExpiry - performance.now());

        this._expiryTimer = setTimeout(() => {
            this._pruneExpired();
            this._scheduleExpiry();
        }, delay);
    }
}

customElements.define("bssid-list", BssidList);
