const themeSelect = document.querySelector("#theme-select");
const tabs = document.querySelector("#playground-tabs");
const panels = document.querySelector("#playground-panels");
const root = document.documentElement;
const activeTabStorageKey = "ap-mapper-playground-active-tab";

const colorSchemePreference = window.matchMedia("(prefers-color-scheme: dark)");

let activeTab = null;
let activePanel = null;
let activeFrame = null;
let activeFrameContainer = null;

function updateColorScheme() {
    const preference = root.dataset.theme;
    const dark = preference === "dark" || (!preference && colorSchemePreference.matches);

    root.classList.toggle("wa-dark", dark);
    root.classList.toggle("wa-light", !dark);
}

themeSelect.addEventListener("change", () => {
    if (themeSelect.value === "system") {
        delete root.dataset.theme;
    } else {
        root.dataset.theme = themeSelect.value;
    }

    updateColorScheme();
    applyTheme(activeFrame);
});

colorSchemePreference.addEventListener("change", () => {
    if (!root.dataset.theme) {
        updateColorScheme();
    }
});

updateColorScheme();

function applyTheme(frame) {
    if (!frame?.isConnected || !frame.contentDocument) {
        return;
    }

    const demoRoot = frame.contentDocument.documentElement;

    if (root.dataset.theme) {
        demoRoot.dataset.theme = root.dataset.theme;
    } else {
        delete demoRoot.dataset.theme;
    }
}

function selectTab(selectedTab) {
    for (const tab of tabs.querySelectorAll('[role="tab"]')) {
        const selected = tab === selectedTab;
        tab.setAttribute("aria-selected", String(selected));
        tab.tabIndex = selected ? 0 : -1;
    }

    if (activeTab !== selectedTab || !activeFrame?.isConnected) {
        const frameContainer = document.createElement("div");
        frameContainer.className = "playground-frame";

        const frame = document.createElement("iframe");
        frame.src = `/playground/${encodeURIComponent(selectedTab.dataset.file)}`;
        frame.title = selectedTab.dataset.title;
        frame.addEventListener("load", () => {
            applyTheme(frame);
        });

        frameContainer.append(
            frame,
            createResizeHandle(frameContainer, "width"),
            createResizeHandle(frameContainer, "height")
        );

        // Replacing the active panel removes the previous demo document and
        // releases any resources owned by it, including open SSE connections.
        activePanel.replaceChildren(frameContainer);
        activeFrame = frame;
        activeFrameContainer = frameContainer;
        activeTab = selectedTab;
    }

    activePanel.setAttribute("aria-labelledby", selectedTab.id);

    try {
        localStorage.setItem(activeTabStorageKey, selectedTab.dataset.file);
    } catch {
        // Tab selection still works when browser storage is unavailable.
    }
}

function getDevicePixelRatio() {
    return Number.isFinite(window.devicePixelRatio) && window.devicePixelRatio > 0
        ? window.devicePixelRatio
        : 1;
}

function updateScaledFrame(frame, logicalWidth, logicalHeight, scale) {
    const iframe = frame.querySelector("iframe");

    frame.dataset.displayScale = String(scale);
    frame.dataset.logicalWidth = String(logicalWidth);
    frame.dataset.logicalHeight = String(logicalHeight);

    frame.style.width = `${logicalWidth * scale}px`;
    frame.style.height = `${logicalHeight * scale}px`;

    iframe.style.width = `${logicalWidth}px`;
    iframe.style.height = `${logicalHeight}px`;
    iframe.style.transform = `scale(${scale})`;
}

function updateFrameDisplaySize(frame, displayWidth, displayHeight, dimension) {
    const scale = Number(frame.dataset.displayScale);

    if (Number.isFinite(scale) && scale > 0) {
        updateScaledFrame(frame, displayWidth / scale, displayHeight / scale, scale);
        return;
    }

    if (dimension !== "height") {
        frame.style.width = `${displayWidth}px`;
    }

    if (dimension !== "width") {
        frame.style.height = `${displayHeight}px`;
    }
}

function resetFrameScaling(frame) {
    const iframe = frame.querySelector("iframe");

    delete frame.dataset.displayScale;
    delete frame.dataset.logicalWidth;
    delete frame.dataset.logicalHeight;

    iframe.style.removeProperty("width");
    iframe.style.removeProperty("height");
    iframe.style.removeProperty("transform");
}

function applyViewportPreset(preset) {
    const frame = activeFrameContainer;

    if (!frame) {
        return;
    }

    const available = frame.parentElement.getBoundingClientRect();
    const isTablet = preset.startsWith("tablet");
    const widthFactor = preset.endsWith("half") ? 0.5
        : preset.endsWith("third") ? 1 / 3
            : 1;

    if (isTablet) {
        const scale = 1 / getDevicePixelRatio();
        const logicalWidth = Math.min(1024, available.width / scale) * widthFactor;
        updateScaledFrame(frame, logicalWidth, 768, scale);
    } else {
        resetFrameScaling(frame);
        frame.style.width = `${available.width * widthFactor}px`;
        frame.style.removeProperty("height");
    }
}

function createResizeHandle(container, dimension) {
    const handle = document.createElement("button");
    handle.type = "button";
    handle.className = `playground-frame-resize-handle playground-frame-resize-handle--${dimension}`;
    handle.setAttribute("aria-label", dimension === "width"
        ? "Resize demo width"
        : "Resize demo height");
    handle.title = dimension === "width"
        ? "Drag to resize width"
        : "Drag to resize height";

    handle.addEventListener("pointerdown", event => {
        if (event.button !== 0) {
            return;
        }

        event.preventDefault();
        const bounds = container.getBoundingClientRect();
        const parentBounds = container.parentElement.getBoundingClientRect();
        const start = {
            pointerId: event.pointerId,
            x: event.clientX,
            y: event.clientY,
            width: bounds.width,
            height: bounds.height,
            maxWidth: parentBounds.width
        };

        handle.setPointerCapture(event.pointerId);
        container.classList.add("is-resizing");

        function resize(moveEvent) {
            if (moveEvent.pointerId !== start.pointerId) return;

            if (dimension === "width") {
                const width = Math.min(start.maxWidth, Math.max(240, start.width + moveEvent.clientX - start.x));
                updateFrameDisplaySize(container, width, start.height, "width");
            } else {
                const height = Math.max(180, start.height + moveEvent.clientY - start.y);
                updateFrameDisplaySize(container, start.width, height, "height");
            }
        }

        function finish(endEvent) {
            if (endEvent.pointerId !== start.pointerId) return;

            handle.removeEventListener("pointermove", resize);
            handle.removeEventListener("pointerup", finish);
            handle.removeEventListener("pointercancel", finish);
            container.classList.remove("is-resizing");
        }

        handle.addEventListener("pointermove", resize);
        handle.addEventListener("pointerup", finish);
        handle.addEventListener("pointercancel", finish);
    });

    handle.addEventListener("keydown", event => {
        const bounds = container.getBoundingClientRect();
        const step = event.shiftKey ? 64 : 16;
        let next;

        if (dimension === "width" && event.key === "ArrowLeft") next = Math.max(240, bounds.width - step);
        else if (dimension === "width" && event.key === "ArrowRight") next = bounds.width + step;
        else if (dimension === "height" && event.key === "ArrowUp") next = Math.max(180, bounds.height - step);
        else if (dimension === "height" && event.key === "ArrowDown") next = bounds.height + step;
        else return;

        if (dimension === "width") {
            updateFrameDisplaySize(container, next, bounds.height, "width");
        } else {
            updateFrameDisplaySize(container, bounds.width, next, "height");
        }
        event.preventDefault();
    });

    return handle;
}

window.addEventListener("resize", () => {
    const frame = activeFrameContainer;

    if (!frame || !frame.dataset.logicalWidth || !frame.dataset.logicalHeight) {
        return;
    }

    updateScaledFrame(
        frame,
        Number(frame.dataset.logicalWidth),
        Number(frame.dataset.logicalHeight),
        1 / getDevicePixelRatio()
    );
});

document.querySelectorAll("[data-viewport]").forEach(button => {
    button.addEventListener("click", () => {
        applyViewportPreset(button.dataset.viewport);
    });
});

function createDemo({ file, title }, index) {
    const tab = document.createElement("button");
    tab.type = "button";
    tab.id = `playground-tab-${index}`;
    tab.className = "playground-tab";
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-controls", "playground-panel");
    tab.setAttribute("aria-selected", "false");
    tab.tabIndex = -1;
    tab.textContent = title;
    tab.dataset.file = file;
    tab.dataset.title = title;
    tab.addEventListener("click", () => selectTab(tab));
    tab.addEventListener("keydown", event => {
        const allTabs = [...tabs.querySelectorAll('[role="tab"]')];
        const currentIndex = allTabs.indexOf(tab);
        let nextIndex;

        if (event.key === "ArrowRight") {
            nextIndex = (currentIndex + 1) % allTabs.length;
        } else if (event.key === "ArrowLeft") {
            nextIndex = (currentIndex - 1 + allTabs.length) % allTabs.length;
        } else if (event.key === "Home") {
            nextIndex = 0;
        } else if (event.key === "End") {
            nextIndex = allTabs.length - 1;
        } else {
            return;
        }

        event.preventDefault();
        allTabs[nextIndex].focus();
        selectTab(allTabs[nextIndex]);
    });

    tabs.append(tab);
    return tab;
}

async function loadDemos() {
    try {
        const response = await fetch("/playground/index.json");

        if (!response.ok) {
            throw new Error(`Could not load playground index: ${response.status}`);
        }

        const demos = await response.json();

        if (!Array.isArray(demos) || demos.length === 0) {
            throw new Error("The playground index does not contain any demos.");
        }

        tabs.replaceChildren();
        panels.replaceChildren();

        activePanel = document.createElement("section");
        activePanel.id = "playground-panel";
        activePanel.className = "playground-panel";
        activePanel.setAttribute("role", "tabpanel");
        panels.append(activePanel);

        const demoTabs = demos.map((demo, index) => {
            if (typeof demo.file !== "string" || !demo.file.endsWith(".html")
                || demo.file.includes("/") || demo.file.includes("\\")
                || typeof demo.title !== "string") {
                throw new Error("Every playground demo needs a local HTML file and a title.");
            }

            return createDemo(demo, index);
        });

        let rememberedFile;

        try {
            rememberedFile = localStorage.getItem(activeTabStorageKey);
        } catch {
            // Fall back to the first demo when browser storage is unavailable.
        }

        const initialTab = demoTabs.find(tab => tab.dataset.file === rememberedFile)
            ?? demoTabs[0];
        selectTab(initialTab);
    } catch (error) {
        panels.textContent = "Could not load playground demos.";
        console.error(error);
    }
}

loadDemos();
