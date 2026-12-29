// 版本检查模块（指向当前维护仓库 GitHub Releases）
const REPO_RELEASES_API = 'https://api.github.com/repos/daylight555/LibreTV-App/releases/latest';
const REPO_RELEASES_PAGE = 'https://github.com/daylight555/LibreTV-App/releases';

async function checkForUpdates() {
    const currentVersion = (typeof SITE_CONFIG !== 'undefined' && SITE_CONFIG.version)
        ? SITE_CONFIG.version
        : '2.0.0-alpha.1';

    let rawJson;
    if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function') {
        const resp = await window.__TAURI__.core.invoke('make_http_request', {
            options: {
                url: REPO_RELEASES_API,
                method: 'GET',
                headers: { Accept: 'application/vnd.github+json' },
                timeout_secs: 10,
                response_as_text: true
            }
        });
        if (resp.status < 200 || resp.status >= 300) {
            throw new Error(`HTTP ${resp.status}`);
        }
        rawJson = resp.body;
    } else {
        const resp = await fetch(REPO_RELEASES_API, {
            headers: { Accept: 'application/vnd.github+json' }
        });
        if (!resp.ok) {
            throw new Error(`HTTP ${resp.status}`);
        }
        rawJson = await resp.text();
    }

    const release = JSON.parse(rawJson);
    const latestTag = (release.tag_name || '').replace(/^v/, '');
    return {
        current: currentVersion,
        latest: latestTag || currentVersion,
        hasUpdate: Boolean(latestTag && latestTag !== currentVersion),
        releaseUrl: release.html_url || REPO_RELEASES_PAGE
    };
}

function addVersionInfoToFooter() {
    const currentVersion = (typeof SITE_CONFIG !== 'undefined' && SITE_CONFIG.version)
        ? SITE_CONFIG.version
        : '2.0.0-alpha.1';

    const versionElement = document.createElement('p');
    versionElement.className = 'text-gray-500 text-xs mt-1 text-center md:text-left';
    versionElement.innerHTML = `版本: v${currentVersion}`;

    const footerElement = document.querySelector('.footer p.text-gray-500.text-sm');
    if (footerElement) {
        footerElement.insertAdjacentElement('afterend', versionElement);
    }

    checkForUpdates().then((info) => {
        if (info.hasUpdate) {
            versionElement.innerHTML = `版本: v${info.current} <a href="${info.releaseUrl}" target="_blank" class="ml-2 px-1.5 py-0.5 bg-yellow-600 text-white rounded text-xs">发现新版本 v${info.latest}</a>`;
        } else {
            versionElement.innerHTML = `版本: v${info.current} <span class="ml-1 text-green-400">(最新)</span>`;
        }
    }).catch((err) => {
        console.debug('[VersionCheck] 跳过版本检查:', err.message || err);
    });
}

document.addEventListener('DOMContentLoaded', addVersionInfoToFooter);
