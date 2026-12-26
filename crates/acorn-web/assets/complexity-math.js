(() => {
    const katexSource = document.currentScript.dataset.katex;
    let loading = false;
    const render = () => {
        for (const node of document.querySelectorAll(".complexity-math[data-latex]")) {
            const latex = node.dataset.latex;
            if (node.dataset.rendered !== latex) {
                node.dataset.rendered = latex;
                try {
                    window.katex.render(latex, node, { displayMode: node.dataset.display === "true", output: "mathml", throwOnError: true });
                } catch {
                    node.textContent = node.getAttribute("data-notation") ?? latex;
                }
            }
        }
    };
    const update = () => {
        if (document.querySelector(".complexity-math[data-latex]")) {
            if (window.katex) render();
            else if (!loading) {
                loading = true;
                const script = document.createElement("script");
                script.src = katexSource;
                script.onload = render;
                document.head.append(script);
            }
        }
    };
    const start = () => {
        update();
        new MutationObserver(update).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-latex"] });
    };
    if (document.body) start();
    else document.addEventListener("DOMContentLoaded", start, { once: true });
})();
