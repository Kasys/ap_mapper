const themeSelect = document.querySelector("#theme-select");
const root = document.documentElement;

themeSelect.addEventListener("change", () => {
    if (themeSelect.value === "system") {
        delete root.dataset.theme;
        return;
    }

    root.dataset.theme = themeSelect.value;
});
