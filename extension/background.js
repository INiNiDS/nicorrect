chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
    if (request.action === "fixText") {
        fetch("http://localhost:9123/fix", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ text: request.text }),
        })
            .then((res) => res.json())
            .then((data) => sendResponse({ text: data.text }))
            .catch((err) => {
                console.error("Nicorrect server error:", err);
                sendResponse({ text: request.text });
            });

        return true;
    }
});