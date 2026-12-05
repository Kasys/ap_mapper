const themeSelect = document.querySelector("#theme-select");
const tabs = document.querySelector("#playground-tabs");
const panels = document.querySelector("#playground-panels");
const root = document.documentElement;
const activeTabStorageKey = "ap-mapper-playground-active-tab";

themeSelect.addEventListener("change", () => {
    if (themeSelect.value === "system") {
        delete root.dataset.theme;
    } else {
        root.dataset.theme = themeSelect.value;
    }

    for (const frame of panels.querySelectorAll("iframe")) {
        applyTheme(frame);
    }
});

function applyTheme(frame) {
    if (!frame.contentDocument) {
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

        const panel = document.getElementById(tab.getAttribute("aria-controls"));
        panel.hidden = !selected;

    }

    try {
        localStorage.setItem(activeTabStorageKey, selectedTab.dataset.file);
    } catch {
        // Tab selection still works when browser storage is unavailable.
    }
}

function createResizeHandle(container, dimension) {
    const handle = document.createElement("button");
    handle.type = "button";
    handle.className = "playground-frame-resize-handle";
    handle.addEventListener("pointerdown", event => {
        if (event.button !== 0) {
            return;
        }

        event.preventDefault();
        const bounds = container.getBoundingClientRect();
        handle.setPointerCapture(event.pointerId);
        container.classList.add("is-resizing");

        const start = {
            pointerId: event.pointerId,
            x: event.clientX,
            y: event.clientY,
            width: bounds.width,
            height: bounds.height
        };

        function resize(moveEvent) {
            if (moveEvent.pointerId !== start.pointerId) {
                return;
            }

            const panel = container.parentElement.getBoundingClientRect();

            if (dimension === "width") {
                const width = Math.min(panel.width, Math.max(240, start.width + moveEvent.clientX - start.x));
                container.style.width = `${width}px`;
            } else {
                const height = Math.min(panel.height, Math.max(180, start.height + moveEvent.clientY - start.y));
                container.style.height = `${height}px`;
            }
        }

        function finish(endEvent) {
            if (endEvent.pointerId !== start.pointerId) {
                return;
            }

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
        const panel = container.parentElement.getBoundingClientRect();
        const bounds = container.getBoundingClientRect();
        const step = event.shiftKey ? 64 : 16;
        let next;

        if (dimension === "width") {
            if (event.key === "ArrowLeft") next = Math.max(240, bounds.width - step);
            else if (event.key === "ArrowRight") next = Math.min(panel.width, bounds.width + step);
        } else {
            if (event.key === "ArrowUp") next = Math.max(180, bounds.height - step);
            else if (event.key === "ArrowDown") next = Math.min(panel.height, bounds.height + step);
        }

        if (event.key === "Home") {
            container.style.removeProperty(dimension);
            event.preventDefault();
        } else if (next !== undefined) {
            container.style[dimension] = `${next}px`;
            event.preventDefault();
        }
    });

    handle.addEventListener("dblclick", () => {
        container.style.removeProperty(dimension);
    });

    return handle;
}

function createDemo({ file, title }, index) {
    const tabId = `playground-tab-${index}`;
    const panelId = `playground-panel-${index}`;

    const tab = document.createElement("button");
    tab.type = "button";
    tab.id = tabId;
    tab.className = "playground-tab";
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-controls", panelId);
    tab.setAttribute("aria-selected", "false");
    tab.tabIndex = -1;
    tab.textContent = title;
    tab.dataset.file = file;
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

    const panel = document.createElement("section");
    panel.id = panelId;
    panel.className = "playground-panel";
    panel.setAttribute("role", "tabpanel");
    panel.setAttribute("aria-labelledby", tabId);
    panel.hidden = true;

    const frameContainer = document.createElement("div");
    frameContainer.className = "playground-frame";

    const frame = document.createElement("iframe");
    frame.src = `./playground/${encodeURIComponent(file)}`;
    frame.title = title;
    frame.loading = "lazy";
    frame.addEventListener("load", () => {
        applyTheme(frame);
    });

    const horizontalHandle = createResizeHandle(frameContainer, "width");
    horizontalHandle.className = "playground-frame-resize-handle playground-frame-resize-handle--horizontal";
    horizontalHandle.setAttribute("aria-label", `Resize ${title} width`);
    horizontalHandle.title = "Drag to resize width; double-click to reset";

    const verticalHandle = createResizeHandle(frameContainer, "height");
    verticalHandle.className = "playground-frame-resize-handle playground-frame-resize-handle--vertical";
    verticalHandle.setAttribute("aria-label", `Resize ${title} height`);
    verticalHandle.title = "Drag to resize height; double-click to reset";

    frameContainer.append(frame, horizontalHandle, verticalHandle);
    panel.append(frameContainer);
    tabs.append(tab);
    panels.append(panel);

    return tab;
}

async function loadDemos() {
    try {
        const response = await fetch("./playground/index.json");

        if (!response.ok) {
            throw new Error(`Could not load playground index: ${response.status}`);
        }

        const demos = await response.json();

        if (!Array.isArray(demos) || demos.length === 0) {
            throw new Error("The playground index does not contain any demos.");
        }

        panels.replaceChildren();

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
