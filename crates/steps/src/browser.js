// The browser controls where downloads land. Never assume a writable local path.
export function download_project(name, bytes, rename) {
    if (rename) name = window.prompt("Download project as", name)?.trim();
    if (!name) return false;
    const link = document.createElement("a");
    link.download = /\.steps$/i.test(name) ? name : name + ".steps";
    const url = URL.createObjectURL(new Blob([bytes], { type: "application/octet-stream" }));
    link.href = url;
    document.body.appendChild(link);
    try {
        link.click();
    } finally {
        link.remove();
        setTimeout(() => URL.revokeObjectURL(url), 30000);
    }
    return true;
}

function warnBeforeLeaving(event) {
    event.preventDefault();
    event.returnValue = true;
}

export function page_state(dirty) {
    const loading = document.getElementById("loading");
    if (loading) {
        loading.remove();
        document.getElementById("steps").focus({ preventScroll: true });
    }
    if (dirty) window.addEventListener("beforeunload", warnBeforeLeaving);
    else window.removeEventListener("beforeunload", warnBeforeLeaving);
}
