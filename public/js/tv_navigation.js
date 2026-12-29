// Android TV D-Pad 空间焦点导航、横屏全屏控制与 Rust 历史/收藏桥接
(function () {
    const FOCUSABLE_SELECTOR = [
        'button:not([disabled])',
        'a[href]',
        'input:not([disabled]):not([type="hidden"])',
        'select:not([disabled])',
        '[tabindex]:not([tabindex="-1"])',
        '[onclick]'
    ].join(',');

    function injectTvFocusStyles() {
        if (document.getElementById('tv-nav-style')) return;
        const style = document.createElement('style');
        style.id = 'tv-nav-style';
        style.textContent = `
            body.tv-dpad-active :focus {
                outline: 3px solid #ec4899 !important;
                outline-offset: 2px !important;
                box-shadow: 0 0 0 6px rgba(236, 72, 153, 0.28) !important;
            }
        `;
        document.head.appendChild(style);
    }

    function isVisible(el) {
        if (!el) return false;
        const rect = el.getBoundingClientRect();
        if (rect.width === 0 || rect.height === 0) return false;
        const style = window.getComputedStyle(el);
        return style.visibility !== 'hidden' && style.display !== 'none' && style.opacity !== '0';
    }

    function getFocusables() {
        return Array.from(document.querySelectorAll(FOCUSABLE_SELECTOR)).filter(isVisible);
    }

    function findNextFocusable(current, direction) {
        const candidates = getFocusables().filter((el) => el !== current);
        if (!candidates.length) return null;
        if (!current || !isVisible(current)) return candidates[0];

        const curRect = current.getBoundingClientRect();
        const cx = curRect.left + curRect.width / 2;
        const cy = curRect.top + curRect.height / 2;

        let best = null;
        let bestScore = Infinity;

        for (const el of candidates) {
            const r = el.getBoundingClientRect();
            const ex = r.left + r.width / 2;
            const ey = r.top + r.height / 2;
            const dx = ex - cx;
            const dy = ey - cy;

            let primary = 0;
            let secondary = 0;
            if (direction === 'ArrowRight') {
                if (dx <= 4) continue;
                primary = dx;
                secondary = Math.abs(dy);
            } else if (direction === 'ArrowLeft') {
                if (dx >= -4) continue;
                primary = -dx;
                secondary = Math.abs(dy);
            } else if (direction === 'ArrowDown') {
                if (dy <= 4) continue;
                primary = dy;
                secondary = Math.abs(dx);
            } else if (direction === 'ArrowUp') {
                if (dy >= -4) continue;
                primary = -dy;
                secondary = Math.abs(dx);
            }

            const score = primary + secondary * 2.5;
            if (score < bestScore) {
                bestScore = score;
                best = el;
            }
        }
        return best;
    }

    async function toggleLandscapeFullscreen() {
        const target = document.getElementById('player') || document.querySelector('video') || document.documentElement;
        const isDocFs = Boolean(document.fullscreenElement || document.webkitFullscreenElement);

        // 桌面端 Tauri 窗口全屏联动
        const tauriWin = window.__TAURI__ && window.__TAURI__.window && typeof window.__TAURI__.window.getCurrentWindow === 'function'
            ? window.__TAURI__.window.getCurrentWindow()
            : null;

        try {
            if (isDocFs) {
                if (document.exitFullscreen) {
                    await document.exitFullscreen();
                } else if (document.webkitExitFullscreen) {
                    document.webkitExitFullscreen();
                }
                if (screen.orientation && typeof screen.orientation.unlock === 'function') {
                    try { screen.orientation.unlock(); } catch (_) {}
                }
                if (tauriWin && typeof tauriWin.setFullscreen === 'function') {
                    await tauriWin.setFullscreen(false);
                }
            } else {
                if (target.requestFullscreen) {
                    await target.requestFullscreen();
                } else if (target.webkitRequestFullscreen) {
                    target.webkitRequestFullscreen();
                }
                if (screen.orientation && typeof screen.orientation.lock === 'function') {
                    try { await screen.orientation.lock('landscape'); } catch (_) {}
                }
                if (tauriWin && typeof tauriWin.setFullscreen === 'function') {
                    await tauriWin.setFullscreen(true);
                }
            }
        } catch (err) {
            console.warn('[Fullscreen] 切换全屏/横屏失败:', err);
        }
    }

    function setupKeyNavigation() {
        document.addEventListener('pointerdown', () => {
            document.body.classList.remove('tv-dpad-active');
        }, { passive: true });

        document.addEventListener('keydown', (e) => {
            const active = document.activeElement;
            const isTextInput = active && (active.tagName === 'INPUT' || active.tagName === 'TEXTAREA');

            // 播放页快捷键（非输入状态）
            const video = document.querySelector('video');
            if (video && !isTextInput && (document.fullscreenElement || window.location.pathname.endsWith('player.html'))) {
                if (e.key === ' ' && active === document.body) {
                    e.preventDefault();
                    if (video.paused) video.play(); else video.pause();
                    return;
                }
                if (document.fullscreenElement && (e.key === 'ArrowRight' || e.key === 'ArrowLeft')) {
                    e.preventDefault();
                    video.currentTime = Math.max(0, video.currentTime + (e.key === 'ArrowRight' ? 10 : -10));
                    return;
                }
            }

            if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(e.key)) {
                if (isTextInput && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) return;
                document.body.classList.add('tv-dpad-active');
                const next = findNextFocusable(active, e.key);
                if (next) {
                    e.preventDefault();
                    if (!next.hasAttribute('tabindex') && next.tagName !== 'BUTTON' && next.tagName !== 'A' && next.tagName !== 'INPUT') {
                        next.setAttribute('tabindex', '0');
                    }
                    next.focus({ preventScroll: false });
                    next.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'smooth' });
                }
                return;
            }

            if ((e.key === 'Enter' || e.key === 'NumpadEnter') && !isTextInput && active && active !== document.body) {
                if (active.tagName !== 'BUTTON' && active.tagName !== 'A') {
                    e.preventDefault();
                    active.click();
                }
                return;
            }

            if (e.key === 'Escape' || e.key === 'GoBack' || e.key === 'BrowserBack') {
                if (document.fullscreenElement) {
                    e.preventDefault();
                    toggleLandscapeFullscreen();
                }
            }
        });
    }

    // Rust 侧历史记录与收藏夹持久化桥接
    function getInvoke() {
        return window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function'
            ? window.__TAURI__.core.invoke
            : null;
    }

    window.rustUserData = {
        async listHistory() {
            const invoke = getInvoke();
            return invoke ? invoke('list_history') : [];
        },
        async upsertHistory(item) {
            const invoke = getInvoke();
            return invoke ? invoke('upsert_history', { item }) : [];
        },
        async removeHistory(sourceId, vodId) {
            const invoke = getInvoke();
            return invoke ? invoke('remove_history', { sourceId, vodId }) : [];
        },
        async clearHistory() {
            const invoke = getInvoke();
            if (invoke) await invoke('clear_history');
        },
        async listFavorites() {
            const invoke = getInvoke();
            return invoke ? invoke('list_favorites') : [];
        },
        async toggleFavorite(item) {
            const invoke = getInvoke();
            return invoke ? invoke('toggle_favorite', { item }) : [false, []];
        }
    };

    window.toggleLandscapeFullscreen = toggleLandscapeFullscreen;

    document.addEventListener('DOMContentLoaded', () => {
        injectTvFocusStyles();
        setupKeyNavigation();
    });
})();
