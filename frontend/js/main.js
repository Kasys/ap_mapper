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

function applyViewportPreset(preset) {
    const frame = panels.querySelector(".playground-panel:not([hidden]) .playground-frame");

    if (!frame) {
        return;
    }

    const availableWidth = frame.parentElement.getBoundingClientRect().width;
    const tabletWidth = Math.min(768, availableWidth);
    const widths = {
        full: null,
        tablet: tabletWidth,
        "screen-half": availableWidth / 2,
        "screen-third": availableWidth / 3,
        "tablet-half": tabletWidth / 2,
        "tablet-third": tabletWidth / 3
    };

    const width = widths[preset];

    if (width === null || width === undefined) {
        frame.style.removeProperty("width");
    } else {
        frame.style.width = `${width}px`;
    }
}

document.querySelectorAll("[data-viewport]").forEach(button => {
    button.addEventListener("click", () => {
        applyViewportPreset(button.dataset.viewport);
    });
});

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

    frameContainer.append(frame);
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
