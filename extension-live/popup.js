document.getElementById('downloadBtn').addEventListener('click', async () => {
    const format = document.getElementById('formatSelect').value;
    const statusEl = document.getElementById('status');
    const btn = document.getElementById('downloadBtn');

    let [tab] = await chrome.tabs.query({ active: true, currentWindow: true });

    if (!tab || (!tab.url.includes('youtube.com/watch') && !tab.url.includes('youtu.be/'))) {
        statusEl.style.color = '#d32f2f';
        statusEl.textContent = 'Error: Please open a YouTube video first.';
        return;
    }

    let cleanUrl = tab.url;
    try {
        const urlObj = new URL(tab.url);
        if (urlObj.searchParams.has('v')) {
            cleanUrl = `https://www.youtube.com/watch?v=${urlObj.searchParams.get('v')}`;
        } else if (urlObj.hostname.includes('youtu.be')) {
            cleanUrl = `https://youtu.be${urlObj.pathname}`;
        }
    } catch (e) {
        console.warn("Failed to parse URL, using raw URL instead.");
    }

    btn.disabled = true;
    statusEl.style.color = '#333';
    statusEl.innerHTML = 'Handing off to background process...';

    chrome.runtime.sendMessage({
        action: 'startDownload',
        url: cleanUrl,
        format: format
    }, (response) => {
        statusEl.style.color = 'green';
        statusEl.textContent = 'Processing in background! You can safely close this menu.';
        setTimeout(() => { window.close(); }, 2000);
    });
});