// Rust libretv-core 空壳数据源管理桥接模块
(function () {
    function getTauriInvoke() {
        if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function') {
            return window.__TAURI__.core.invoke;
        }
        return null;
    }

    function notify(msg, type = 'info') {
        if (typeof showToast === 'function') {
            showToast(msg, type);
        } else {
            console.log(`[RustSources][${type}] ${msg}`);
        }
    }

    function updateEmptyShellBanner(sourceCount) {
        const banner = document.getElementById('emptyShellBanner');
        if (!banner) return;
        if (sourceCount === 0) {
            banner.classList.remove('hidden');
        } else {
            banner.classList.add('hidden');
        }
    }

    let cachedRustSources = [];

    function renderRustSourcesManager(sources) {
        const listEl = document.getElementById('rustSourcesList');
        if (!listEl) return;
        if (!sources.length) {
            listEl.innerHTML = '';
            return;
        }
        listEl.innerHTML = sources.map((s) => `
            <div class="flex items-center justify-between text-xs py-1 px-2 rounded bg-[#181818] border border-[#2a2a2a]">
                <span class="truncate text-gray-200 mr-2" title="${s.api_url}">${s.name}</span>
                <button onclick="removeRustSource('${s.id}')" class="text-red-400 hover:text-red-300 text-[11px] px-1.5 py-0.5 rounded bg-red-950/50">删除</button>
            </div>
        `).join('');
    }

    async function removeRustSource(sourceId) {
        const invoke = getTauriInvoke();
        if (!invoke) return;
        try {
            const next = cachedRustSources.filter((s) => s.id !== sourceId);
            await invoke('save_sources', { sources: next });
            await syncRustSourcesToUI();
            notify('已删除数据源', 'success');
        } catch (err) {
            notify(`删除失败: ${err.error || err.message || err}`, 'error');
        }
    }

    async function syncSelectedAPIsToRust(enabledIds) {
        const invoke = getTauriInvoke();
        if (!invoke || !cachedRustSources.length) return;
        const enabledSet = new Set(enabledIds || []);
        const updated = cachedRustSources.map((s) => ({
            ...s,
            enabled: enabledSet.has(s.id)
        }));
        try {
            await invoke('save_sources', { sources: updated });
            cachedRustSources = updated;
        } catch (err) {
            console.warn('[RustSources] 同步启用状态失败:', err);
        }
    }

    async function rustAggregateSearch(query) {
        const invoke = getTauriInvoke();
        if (!invoke) return null;
        return invoke('aggregate_search', { query });
    }

    function installGlobalImageProxyFallback() {
        document.addEventListener('error', async (event) => {
            const target = event.target;
            if (!target || target.tagName !== 'IMG') return;
            const src = target.getAttribute('src') || '';
            if (!src || !(src.startsWith('http://') || src.startsWith('https://'))) return;
            if (target.dataset.rustProxied === '1') return;
            target.dataset.rustProxied = '1';
            const dataUrl = await proxyImageUrl(src);
            if (dataUrl && dataUrl !== src) {
                target.src = dataUrl;
            }
        }, true);
    }

    async function syncRustSourcesToUI() {
        const invoke = getTauriInvoke();
        if (!invoke) {
            updateEmptyShellBanner(Object.keys(API_SITES || {}).length);
            return [];
        }

        try {
            const sources = await invoke('list_sources');
            cachedRustSources = sources;
            renderRustSourcesManager(sources);
            // 同步到前端全局 API_SITES 与 selectedAPIs
            if (typeof API_SITES === 'object' && API_SITES !== null) {
                Object.keys(API_SITES).forEach((k) => delete API_SITES[k]);
                sources.forEach((src) => {
                    API_SITES[src.id] = {
                        api: src.api_url,
                        name: src.name,
                        detail: src.detail_url || undefined,
                        group: src.group || undefined
                    };
                });
            }

            if (typeof selectedAPIs !== 'undefined') {
                const enabledIds = sources.filter((s) => s.enabled).map((s) => s.id);
                selectedAPIs.length = 0;
                enabledIds.forEach((id) => selectedAPIs.push(id));
                localStorage.setItem('selectedAPIs', JSON.stringify(enabledIds));
            }

            if (typeof initAPICheckboxes === 'function') {
                initAPICheckboxes();
            }
            if (typeof updateSelectedApiCount === 'function') {
                updateSelectedApiCount();
            }

            updateEmptyShellBanner(sources.length);
            return sources;
        } catch (err) {
            console.error('[RustSources] Failed to sync sources:', err);
            return [];
        }
    }

    async function importSubscriptionFromInput() {
        const invoke = getTauriInvoke();
        if (!invoke) {
            notify('当前非 Tauri 客户端环境，无法调用 Rust 订阅引擎', 'error');
            return;
        }
        const input = document.getElementById('subscriptionUrlInput');
        const url = input ? input.value.trim() : '';
        if (!url || !(url.startsWith('http://') || url.startsWith('https://'))) {
            notify('请输入有效的 http:// 或 https:// 订阅地址', 'error');
            return;
        }
        try {
            notify('正在拉取远程订阅...', 'info');
            const count = await invoke('fetch_subscription', { url });
            await syncRustSourcesToUI();
            notify(`订阅拉取成功，已导入 ${count} 个数据源`, 'success');
        } catch (err) {
            notify(`订阅拉取失败: ${err.error || err.message || err}`, 'error');
        }
    }

    function importRustSourcesFile() {
        const invoke = getTauriInvoke();
        if (!invoke) {
            notify('当前非 Tauri 客户端环境', 'error');
            return;
        }
        const picker = document.createElement('input');
        picker.type = 'file';
        picker.accept = '.json,application/json';
        picker.onchange = async (e) => {
            const file = e.target.files && e.target.files[0];
            if (!file) return;
            try {
                const rawJson = await file.text();
                const count = await invoke('import_sources_json', { rawJson });
                await syncRustSourcesToUI();
                notify(`成功导入 ${count} 个数据源`, 'success');
            } catch (err) {
                notify(`导入失败: ${err.error || err.message || err}`, 'error');
            }
        };
        picker.click();
    }

    async function exportRustSourcesFile() {
        const invoke = getTauriInvoke();
        if (!invoke) {
            notify('当前非 Tauri 客户端环境', 'error');
            return;
        }
        try {
            const json = await invoke('export_sources_json');
            const blob = new Blob([json], { type: 'application/json;charset=utf-8' });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = `libretv-sources-${Date.now()}.json`;
            document.body.appendChild(a);
            a.click();
            document.body.removeChild(a);
            URL.revokeObjectURL(url);
            notify('已导出数据源配置 JSON', 'success');
        } catch (err) {
            notify(`导出失败: ${err.error || err.message || err}`, 'error');
        }
    }

    async function probeAllRustSources() {
        const invoke = getTauriInvoke();
        const container = document.getElementById('probeResultsList');
        if (!invoke) {
            notify('当前非 Tauri 客户端环境', 'error');
            return;
        }
        if (container) {
            container.innerHTML = '<p class="text-xs text-gray-400">正在并发测速，请稍候...</p>';
        }
        try {
            const results = await invoke('probe_sources');
            if (!container) return;
            if (!results.length) {
                container.innerHTML = '<p class="text-xs text-gray-500">当前没有已配置的数据源，请先导入或订阅。</p>';
                return;
            }
            container.innerHTML = results.map((r) => {
                const badge = r.ok
                    ? `<span class="text-green-400 font-mono">${r.latency_ms}ms</span>`
                    : `<span class="text-red-400">${r.error || '不可用'}</span>`;
                return `<div class="flex justify-between items-center text-xs py-1 border-b border-[#262626]">
                    <span class="text-gray-200 truncate mr-2">${r.source_name}</span>
                    ${badge}
                </div>`;
            }).join('');
        } catch (err) {
            if (container) {
                container.innerHTML = `<p class="text-xs text-red-400">测速出错: ${err.error || err.message || err}</p>`;
            }
        }
    }

    async function proxyImageUrl(url, referer = null) {
        const invoke = getTauriInvoke();
        if (!invoke || !url) return url;
        try {
            const res = await invoke('proxy_image', { url, referer });
            return res && res.data_url ? res.data_url : url;
        } catch (_) {
            return url;
        }
    }

    async function addSingleRustSourceFromInput() {
        const invoke = getTauriInvoke();
        if (!invoke) {
            notify('当前非 Tauri 客户端环境，请确保以桌面/移动端客户端运行', 'error');
            return;
        }
        const nameEl = document.getElementById('newSourceNameInput');
        const urlEl = document.getElementById('newSourceUrlInput');
        const name = nameEl ? nameEl.value.trim() : '';
        const apiUrl = urlEl ? urlEl.value.trim() : '';
        if (!name || !apiUrl || !(apiUrl.startsWith('http://') || apiUrl.startsWith('https://'))) {
            notify('请填写源名称和有效的 http(s):// 接口地址', 'error');
            return;
        }
        const id = 'src_' + Date.now();
        const rawJson = JSON.stringify([{ id, name, api_url: apiUrl, api_type: 'json', enabled: true }]);
        try {
            await invoke('import_sources_json', { rawJson });
            if (nameEl) nameEl.value = '';
            if (urlEl) urlEl.value = '';
            await syncRustSourcesToUI();
            notify(`已添加数据源「${name}」`, 'success');
        } catch (err) {
            notify(`添加失败: ${err.error || err.message || err}`, 'error');
        }
    }

    function playOpenDemoStream(title, streamUrl) {
        const episodes = [streamUrl];
        localStorage.setItem('currentEpisodes', JSON.stringify(episodes));
        localStorage.setItem('currentVideoTitle', title);
        localStorage.setItem('currentEpisodeIndex', '0');
        const params = new URLSearchParams({
            url: streamUrl,
            title,
            index: '0',
            source: '公开开源演示流'
        });
        window.location.href = `player.html?${params.toString()}`;
    }

    window.syncRustSourcesToUI = syncRustSourcesToUI;
    window.importSubscriptionFromInput = importSubscriptionFromInput;
    window.importRustSourcesFile = importRustSourcesFile;
    window.exportRustSourcesFile = exportRustSourcesFile;
    window.probeAllRustSources = probeAllRustSources;
    window.proxyImageUrl = proxyImageUrl;
    window.addSingleRustSourceFromInput = addSingleRustSourceFromInput;
    window.playOpenDemoStream = playOpenDemoStream;
    window.removeRustSource = removeRustSource;
    window.syncSelectedAPIsToRust = syncSelectedAPIsToRust;
    window.rustAggregateSearch = rustAggregateSearch;

    document.addEventListener('DOMContentLoaded', () => {
        installGlobalImageProxyFallback();
        syncRustSourcesToUI();
    });
})();
