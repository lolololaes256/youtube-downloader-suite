chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
    if (request.action === 'startDownload') {
        processDownload(request.url, request.format);

        sendResponse({ status: 'Processing started in background' });
    }
    return true;
});

async function processDownload(url, format) {
    try {
        console.log(`Sending to Rust backend: ${url} as ${format}`);

        const response = await fetch('https://seal-baptist-integration-def.trycloudflare.com/api/prepare', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ url: url, format: format })
        });

        const data = await response.json();

        if (!response.ok || !data.success) {
            throw new Error(data.details || data.message || 'Server returned an error');
        }

        chrome.downloads.download({
            url: data.download_url,
            conflictAction: 'uniquify'
        });

    } catch (error) {
        console.error('Background Download Error:', error);
    }
}