function fixText(text) {
    return new Promise((resolve) => {
        chrome.runtime.sendMessage({action: "fixText", text}, (response) => {
            resolve(response ? response.text : text);
        });
    });
}

document.addEventListener("keydown", async (e) => {
    if (e.altKey && e.code === "KeyX") {
        const active = document.activeElement;
        const selection = window.getSelection();
        const selectedText = selection.toString();

        if (selectedText.trim().length > 0) {
            e.preventDefault();
            const fixed = await fixText(selectedText);
            document.execCommand("insertText", false, fixed); // As i know that method is deprecated, however there is no good alternative.
            return;
        }

        if (active && (active.tagName === "INPUT" || active.tagName === "TEXTAREA")) {
            const fullText = active.value;
            if (!fullText.trim()) return;

            e.preventDefault();
            const fixed = await fixText(fullText);
            active.select();
            document.execCommand("insertText", false, fixed);
            return;
        }

        const editable = active && (active.isContentEditable ? active : active.closest('[contenteditable="true"]'));
        if (editable) {
            const fullText = editable.innerText || editable.textContent;
            if (!fullText.trim()) return;

            e.preventDefault();
            const fixed = await fixText(fullText);

            const range = document.createRange();
            range.selectNodeContents(editable);
            selection.removeAllRanges();
            selection.addRange(range);

            document.execCommand("insertText", false, fixed);
        }
    }
});