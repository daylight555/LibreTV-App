// 桌面端（Windows / macOS / Linux）与 Android 移动端 UI 分离控制器
(function () {
    function detectInitialPlatform() {
        const ua = (navigator.userAgent || '').toLowerCase();
        if (ua.includes('android')) {
            return 'android';
        }
        return 'desktop';
    }

    function applyPlatform(platform) {
        document.documentElement.dataset.platform = platform;
        if (platform === 'desktop') {
            mountDesktopSidebar();
            syncDesktopSidebarActive();
        }
    }

    async function refinePlatformFromRust() {
        try {
            if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function') {
                const os = await window.__TAURI__.core.invoke('get_platform');
                const normalized = os === 'android' ? 'android' : 'desktop';
                document.documentElement.dataset.os = os;
                applyPlatform(normalized);
                const badge = document.getElementById('desktopPlatformLabel');
                if (badge) {
                    const labels = { windows: 'Windows 桌面版', macos: 'macOS 桌面版', linux: 'Linux 桌面版' };
                    badge.textContent = labels[os] || 'Desktop 版';
                }
            }
        } catch (err) {
            console.debug('[PlatformUI] get_platform fallback:', err);
        }
    }

    const NAV_ITEMS = [
        {
            page: 'home',
            label: '首页',
            icon: '<svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6"></path></svg>'
        },
        {
            page: 'search',
            label: '搜索',
            icon: '<svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"></path></svg>'
        },
        {
            page: 'filter',
            label: '筛选',
            icon: '<svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 4a1 1 0 011-1h16a1 1 0 011 1v2.586a1 1 0 01-.293.707l-6.414 6.414a1 1 0 00-.293.707V17l-4 4v-6.586a1 1 0 00-.293.707L3.293 7.293A1 1 0 013 6.586V4z"></path></svg>'
        },
        {
            page: 'history',
            label: '观看历史',
            icon: '<svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>'
        },
        {
            page: 'settings',
            label: '设置',
            icon: '<svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z"></path><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"></path></svg>'
        }
    ];

    function handleDesktopNavClick(pageId, event) {
        if (typeof window.navigateToIndexPageTab === 'function') {
            window.navigateToIndexPageTab(pageId, event);
            return;
        }
        const bottomBtn = document.querySelector(`#bottomNav .nav-item[data-page="${pageId}"]`);
        if (bottomBtn) {
            bottomBtn.click();
        } else if (typeof window.navigateToTab === 'function') {
            window.navigateToTab(pageId);
        }
        syncDesktopSidebarActive(pageId);
    }

    function syncDesktopSidebarActive(forcedPage) {
        const activeBottom = document.querySelector('#bottomNav .nav-item.active');
        const activePage = forcedPage || (activeBottom ? activeBottom.dataset.page : (sessionStorage.getItem('activeTab') || 'home'));
        document.querySelectorAll('#desktopSidebar .desktop-nav-item').forEach((btn) => {
            btn.classList.toggle('active', btn.dataset.page === activePage);
        });
    }

    function mountDesktopSidebar() {
        if (document.getElementById('desktopSidebar') || !document.body) return;

        const sidebar = document.createElement('aside');
        sidebar.id = 'desktopSidebar';
        sidebar.setAttribute('aria-label', '桌面侧边导航');

        const version = (typeof SITE_CONFIG !== 'undefined' && SITE_CONFIG.version) ? `v${SITE_CONFIG.version}` : 'v2.0';
        sidebar.innerHTML = `
            <div class="desktop-brand">
                <img src="./image/retrotv_5520.png" alt="Logo">
                <div>
                    <div class="desktop-brand-title">LibreTV-App Plus</div>
                    <div class="desktop-brand-sub" id="desktopPlatformLabel">Desktop 版</div>
                </div>
            </div>
            <div class="desktop-nav-list">
                ${NAV_ITEMS.map((item) => `
                    <button type="button" class="desktop-nav-item" data-page="${item.page}">
                        ${item.icon}
                        <span>${item.label}</span>
                    </button>
                `).join('')}
            </div>
            <div class="desktop-sidebar-footer">
                <span class="desktop-rust-pill">🦀 Rust Core · Tauri 2</span>
                <span>${version}</span>
            </div>
        `;

        sidebar.querySelectorAll('.desktop-nav-item').forEach((btn) => {
            btn.addEventListener('click', (e) => handleDesktopNavClick(btn.dataset.page, e));
        });

        document.body.prepend(sidebar);

        // 监听底部栏 active 变化（如其他代码触发了 navigateToTab）
        const bottomNav = document.getElementById('bottomNav');
        if (bottomNav) {
            const observer = new MutationObserver(() => syncDesktopSidebarActive());
            observer.observe(bottomNav, { attributes: true, subtree: true, attributeFilter: ['class'] });
        }
    }

    // 首帧尽早设置平台属性，避免闪屏
    document.documentElement.dataset.platform = detectInitialPlatform();

    document.addEventListener('DOMContentLoaded', () => {
        applyPlatform(document.documentElement.dataset.platform || detectInitialPlatform());
        refinePlatformFromRust();
    });
})();
