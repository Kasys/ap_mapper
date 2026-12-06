import "/vendor/webawesome/dist-cdn/components/badge/badge.js";
import "/vendor/webawesome/dist-cdn/components/callout/callout.js";
import "/vendor/webawesome/dist-cdn/components/scroller/scroller.js";
import "/vendor/webawesome/dist-cdn/components/input/input.js";
import "/vendor/webawesome/dist-cdn/components/select/select.js";
import "../bssid-entry/bssid-entry.js";

const RETENTION_MS = 10_000;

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
        this._observations = new Map();
        this._hasReceivedSnapshot = false;
        this._lastScanReceivedAt = null;
        this._scanTimer = null;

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

                .filters wa-input {
                    flex: 1 1 16rem;
                }

                .filters wa-select {
                    flex: 0 1 12rem;
                }

                .toolbar {
                    display: flex;
                    align-items: center;
                    gap: var(--wa-space-s);
                    flex-wrap: wrap;
                }

                .toolbar-heading {
                    display: flex;
                    align-items: center;
                    gap: var(--wa-space-xs);
                    white-space: nowrap;
                }

                .filters {
                    flex: 1 1 24rem;
                    min-width: 0;
                }

                .scan-age {
                    flex: 0 0 2.5rem;
                    width: 2.5rem;
                    height: 2.5rem;
                    margin-inline-start: auto;
                }

                .scan-age svg {
                    display: block;
                    width: 100%;
                    height: 100%;
                    transform: rotate(-90deg);
                }

                .scan-age-track,
                .scan-age-progress {
                    fill: none;
                    stroke-width: 3;
                }

                .scan-age-track {
                    stroke: var(--wa-color-neutral-200);
                }

                .scan-age-progress {
                    stroke: var(--scan-age-color, var(--wa-color-success-600));
                    stroke-linecap: round;
                    stroke-dasharray: 100;
                    stroke-dashoffset: 100;
                }

                .scan-age text {
                    fill: var(--wa-color-text-normal);
                    font: 600 9px var(--wa-font-family-body);
                    text-anchor: middle;
                    dominant-baseline: central;
                }

                .observation[hidden],
                [hidden] {
                    display: none !important;
                }
            </style>

            <section class="wa-stack wa-gap-s layout" aria-label="Discovered BSSIDs">
                <div class="toolbar">
                    <header class="toolbar-heading">
                        <strong>Discovered BSSIDs</strong>
                        <wa-badge data-role="count" variant="neutral" pill>0</wa-badge>
                        <wa-badge data-role="adapter" variant="neutral" pill hidden></wa-badge>
                    </header>

                    <div class="wa-cluster wa-gap-s wa-align-items-end filters" aria-label="Filter BSSIDs">
                    <wa-input data-role="ssid-filter" type="search" size="s" label="SSID" placeholder="Filter by SSID" with-clear></wa-input>
                    <wa-select data-role="band-filter" size="s" label="Band" value="all">
                        <wa-option value="all">All bands</wa-option>
                        <wa-option value="2.4 GHz">2.4 GHz</wa-option>
                        <wa-option value="5 GHz">5 GHz</wa-option>
                        <wa-option value="6 GHz">6 GHz</wa-option>
                        <wa-option value="Unknown">Unknown</wa-option>
                    </wa-select>
                    </div>

                    <div class="scan-age" role="timer" aria-label="Time since last scan" data-role="scan-age">
                        <svg viewBox="0 0 36 36" aria-hidden="true">
                            <circle class="scan-age-track" cx="18" cy="18" r="15.9"></circle>
                            <circle class="scan-age-progress" data-role="scan-age-progress" cx="18" cy="18" r="15.9"></circle>
                            <text data-role="scan-age-text" x="18" y="18" transform="rotate(90 18 18)">0.0s</text>
                        </svg>
                    </div>
                </div>

                <wa-callout data-role="status" variant="neutral" size="s">
                    Connecting to scanner…
                </wa-callout>

                <wa-scroller class="results" orientation="vertical">
                    <div class="wa-stack wa-gap-2xs" data-role="items">
                        <wa-callout data-role="empty" variant="neutral" size="s">
                            Waiting for the first scan result…
                        </wa-callout>
                        <wa-callout data-role="filtered-empty" variant="neutral" size="s" hidden>
                            No BSSIDs match the selected filters.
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
        this._filteredEmptyElement = this.shadowRoot.querySelector('[data-role="filtered-empty"]');
        this._scanAgeElement = this.shadowRoot.querySelector('[data-role="scan-age"]');
        this._scanAgeProgressElement = this.shadowRoot.querySelector('[data-role="scan-age-progress"]');
        this._scanAgeTextElement = this.shadowRoot.querySelector('[data-role="scan-age-text"]');
        this._ssidFilterElement = this.shadowRoot.querySelector('[data-role="ssid-filter"]');
        this._bandFilterElement = this.shadowRoot.querySelector('[data-role="band-filter"]');

        this._ssidFilterElement.addEventListener("input", () => this._renderFilters());
        this._ssidFilterElement.addEventListener("change", () => this._renderFilters());
        this._ssidFilterElement.addEventListener("wa-clear", () => this._renderFilters());
        this._bandFilterElement.addEventListener("input", () => this._renderFilters());
        this._bandFilterElement.addEventListener("change", () => this._renderFilters());
    }

    connectedCallback() {
        this._connect();
        this._startScanAgeTimer();
    }

    disconnectedCallback() {
        this._disconnect();
        clearInterval(this._scanTimer);
        this._scanTimer = null;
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
                band: typeof observation.band === "string" && observation.band.trim()
                    ? observation.band.trim()
                    : null,
                frequency: frequencyMhz
            };

            if (existing) {
                existing.bssid = data;
                existing.entry.bssid = data;
                existing.entry.stale = false;
                existing.lastSeen = now;
            } else {
                const wrapper = document.createElement("div");
                wrapper.className = "wa-stack wa-gap-2xs observation";

                const entry = document.createElement("bssid-entry");
                entry.setAttribute("view", "summary");
                entry.bssid = data;

                wrapper.append(entry);

                const item = {
                    entry,
                    wrapper,
                    bssid: data,
                    lastSeen: now
                };
                this._observations.set(key, item);
                this._insertEntryInOrder(item);
            }

            seen.add(key);
        }

        for (const [key, item] of this._observations) {
            if (seen.has(key)) {
                continue;
            }

            item.entry.stale = true;

            if (now - item.lastSeen >= RETENTION_MS) {
                item.wrapper.remove();
                this._observations.delete(key);
            }
        }

        this._hasReceivedSnapshot = true;
        this._lastScanReceivedAt = performance.now();
        this._renderScanAge();

        if (typeof snapshot.adapter?.name === "string" && snapshot.adapter.name.trim()) {
            this._adapterElement.textContent = snapshot.adapter.name;
            this._adapterElement.hidden = false;
        } else {
            this._adapterElement.hidden = true;
        }

        this._setStatus("", "neutral", true);
        this._renderCount();
    }

    _insertEntryInOrder(item) {
        const compare = (a, b) => {
            const ssidA = a.bssid.ssid.trim().toLocaleLowerCase();
            const ssidB = b.bssid.ssid.trim().toLocaleLowerCase();
            const ssidOrder = ssidA.localeCompare(ssidB);

            if (ssidOrder !== 0) return ssidOrder;

            return a.bssid.mac.localeCompare(b.bssid.mac);
        };

        for (const wrapper of this._itemsElement.querySelectorAll(".observation")) {
            const existing = this._observations.get(
                wrapper.querySelector("bssid-entry")?.bssid?.mac
            );

            if (existing && compare(item, existing) < 0) {
                this._itemsElement.insertBefore(item.wrapper, wrapper);
                return;
            }
        }

        this._itemsElement.append(item.wrapper);
    }

    _startScanAgeTimer() {
        if (this._scanTimer !== null) return;
        this._lastScanReceivedAt ??= performance.now();
        this._renderScanAge();
        this._scanTimer = setInterval(() => this._renderScanAge(), 100);
    }

    _renderScanAge() {
        const elapsedMs = Math.max(0, performance.now() - (this._lastScanReceivedAt ?? performance.now()));
        const ringElapsedMs = Math.max(0, elapsedMs - 2_000);
        const progress = Math.min(ringElapsedMs / 10_000, 1);
        const seconds = Math.floor(elapsedMs / 1000);
        const hue = 120 * (1 - progress);
        this._scanAgeProgressElement.style.strokeDashoffset = String(100 - progress * 100);
        this._scanAgeElement.style.setProperty("--scan-age-color", "hsl(" + hue + " 75% 42%)");
        this._scanAgeTextElement.textContent = seconds + "s";
        this._scanAgeElement.setAttribute("aria-label", seconds + " seconds since last scan");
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
        const visibleCount = [...this._observations.values()]
            .filter(item => this._matchesFilters(item)).length;

        this._countElement.textContent = String(visibleCount);
        this._emptyElement.hidden = this._observations.size > 0;
        this._emptyElement.textContent = this._hasReceivedSnapshot
            ? "No BSSIDs are currently visible."
            : "Waiting for the first scan result…";
        this._filteredEmptyElement.hidden = this._observations.size === 0 || visibleCount > 0;

        for (const item of this._observations.values()) {
            item.wrapper.hidden = !this._matchesFilters(item);
        }
    }

    _renderFilters() {
        this._renderCount();
    }

    _matchesFilters(item) {
        // Web Awesome returns null for an untouched input with no default value.
        const ssidQuery = (this._ssidFilterElement.value ?? "").trim().toLocaleLowerCase();
        const bandFilter = this._bandFilterElement.value ?? this._bandFilterElement.getAttribute("value") ?? "all";
        const bssid = item.bssid ?? {};
        const ssid = typeof bssid.ssid === "string" && bssid.ssid.trim()
            ? bssid.ssid.trim()
            : "Hidden SSID";
        const band = typeof bssid.band === "string" && bssid.band.trim()
            ? bssid.band.trim()
            : "Unknown";

        return ssid.toLocaleLowerCase().includes(ssidQuery) &&
            (bandFilter === "all" || band === bandFilter);
    }


}

customElements.define("bssid-list", BssidList);
