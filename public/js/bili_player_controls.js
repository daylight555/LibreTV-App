// Bilibili 风格播放器底部控制栏（清晰度切换、倍速浮窗、画中画、宽屏模式）
(function () {
    const SPEED_OPTIONS = [3, 2, 1.5, 1.25, 1, 0.75, 0.5];

    function formatQualityLabel(height) {
        if (!height || Number.isNaN(height)) return '自动';
        if (height >= 2160) return '4K 超清';
        if (height >= 1440) return '2K 超清';
        if (height >= 1080) return '1080P 高清';
        if (height >= 720) return '720P 清晰';
        if (height >= 480) return '480P 标清';
        return `${height}P 流畅`;
    }

    function setPlaybackSpeed(rate, persist = true) {
        if (!rate || Number.isNaN(rate)) return;
        try {
            if (typeof dp !== 'undefined' && dp && typeof dp.speed === 'function') {
                dp.speed(rate);
            }
            const video = document.querySelector('video');
            if (video) {
                video.playbackRate = rate;
            }
            const btn = document.getElementById('biliSpeedBtn');
            if (btn) {
                btn.textContent = rate === 1 ? '倍速' : `${rate}x`;
                btn.classList.toggle('bili-active-highlight', rate !== 1);
            }
            document.querySelectorAll('#biliSpeedMenu .bili-popover-item').forEach((item) => {
                item.classList.toggle('active', parseFloat(item.dataset.rate) === rate);
            });
            if (persist) {
                localStorage.setItem('preferredPlaybackSpeed', String(rate));
            }
        } catch (err) {
            console.warn('[BiliControls] 设置倍速失败:', err);
        }
    }

    function renderQualityMenu(hls, video) {
        const btn = document.getElementById('biliQualityBtn');
        const menu = document.getElementById('biliQualityMenu');
        if (!btn || !menu) return;

        const levels = hls && Array.isArray(hls.levels) ? hls.levels : [];
        menu.innerHTML = '';

        if (levels.length > 1) {
            const currentLevel = hls.currentLevel;
            const autoItem = document.createElement('button');
            autoItem.type = 'button';
            autoItem.className = `bili-popover-item${currentLevel === -1 ? ' active' : ''}`;
            autoItem.textContent = '自动';
            autoItem.onclick = () => {
                hls.currentLevel = -1;
                renderQualityMenu(hls, video);
            };
            menu.appendChild(autoItem);

            // 按分辨率从高到低展示
            const indexed = levels
                .map((lvl, idx) => ({ idx, height: lvl.height || 0, bitrate: lvl.bitrate || 0 }))
                .sort((a, b) => b.height - a.height || b.bitrate - a.bitrate);

            indexed.forEach(({ idx, height, bitrate }) => {
                const item = document.createElement('button');
                item.type = 'button';
                item.className = `bili-popover-item${currentLevel === idx ? ' active' : ''}`;
                const kbps = bitrate ? ` (${Math.round(bitrate / 1000)}k)` : '';
                item.textContent = height ? formatQualityLabel(height) : `线路 ${idx + 1}${kbps}`;
                item.onclick = () => {
                    hls.currentLevel = idx;
                    renderQualityMenu(hls, video);
                };
                menu.appendChild(item);
            });

            if (currentLevel === -1) {
                const activeLvl = levels[hls.loadLevel] || levels[hls.nextLoadLevel];
                const h = (activeLvl && activeLvl.height) || (video && video.videoHeight) || 0;
                btn.textContent = h ? formatQualityLabel(h) : '自动';
            } else {
                const chosen = levels[currentLevel];
                btn.textContent = chosen && chosen.height ? formatQualityLabel(chosen.height) : `清晰度 ${currentLevel + 1}`;
            }
        } else {
            const h = (levels[0] && levels[0].height) || (video && video.videoHeight) || 0;
            const label = h ? formatQualityLabel(h) : '原画';
            btn.textContent = label;
            const singleItem = document.createElement('button');
            singleItem.type = 'button';
            singleItem.className = 'bili-popover-item active';
            singleItem.textContent = `${label} (当前源)`;
            menu.appendChild(singleItem);
        }
    }

    async function togglePictureInPicture() {
        const video = document.querySelector('video');
        if (!video) return;
        try {
            if (document.pictureInPictureElement) {
                await document.exitPictureInPicture();
            } else if (document.pictureInPictureEnabled && typeof video.requestPictureInPicture === 'function') {
                await video.requestPictureInPicture();
            }
        } catch (err) {
            console.warn('[BiliControls] 画中画切换失败:', err);
        }
    }

    function toggleWidescreenMode() {
        const active = document.body.classList.toggle('bili-widescreen');
        const btn = document.getElementById('biliWidescreenBtn');
        if (btn) {
            btn.classList.toggle('bili-active-highlight', active);
        }
    }

    function mountBiliPlayerControls(playerInstance, hlsInstance) {
        const container = document.getElementById('player');
        if (!container) return;
        const rightBar = container.querySelector('.dplayer-icons-right');
        if (!rightBar) return;

        // 清理旧注入节点（切集重初始化时）
        rightBar.querySelectorAll('.bili-ctrl-wrap').forEach((n) => n.remove());

        const video = playerInstance && playerInstance.video ? playerInstance.video : container.querySelector('video');

        // 1. 清晰度控件（1080P 高清）
        const qualityWrap = document.createElement('div');
        qualityWrap.className = 'bili-ctrl-wrap';
        qualityWrap.innerHTML = `
            <button type="button" id="biliQualityBtn" class="bili-ctrl-btn" title="清晰度">清晰度</button>
            <div id="biliQualityMenu" class="bili-popover"></div>
        `;

        // 2. 倍速控件
        const speedWrap = document.createElement('div');
        speedWrap.className = 'bili-ctrl-wrap';
        speedWrap.innerHTML = `
            <button type="button" id="biliSpeedBtn" class="bili-ctrl-btn" title="播放倍速">倍速</button>
            <div id="biliSpeedMenu" class="bili-popover">
                ${SPEED_OPTIONS.map((r) => `<button type="button" class="bili-popover-item${r === 1 ? ' active' : ''}" data-rate="${r}">${r.toFixed(r % 1 === 0 ? 1 : (r * 100) % 10 === 0 ? 1 : 2)}x</button>`).join('')}
            </div>
        `;
        speedWrap.querySelectorAll('.bili-popover-item').forEach((item) => {
            item.addEventListener('click', (e) => {
                e.stopPropagation();
                setPlaybackSpeed(parseFloat(item.dataset.rate));
                speedWrap.classList.remove('open');
            });
        });

        // 3. 画中画按钮
        const pipWrap = document.createElement('div');
        pipWrap.className = 'bili-ctrl-wrap';
        pipWrap.innerHTML = `
            <button type="button" id="biliPipBtn" class="bili-ctrl-btn bili-ctrl-icon-btn" title="画中画">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <rect x="2" y="4" width="20" height="16" rx="2"></rect>
                    <rect x="12" y="11" width="7" height="6" rx="1" fill="currentColor"></rect>
                </svg>
            </button>
        `;
        pipWrap.querySelector('#biliPipBtn').addEventListener('click', togglePictureInPicture);

        // 4. 宽屏模式按钮（桌面端）
        const wideWrap = document.createElement('div');
        wideWrap.id = 'biliWidescreenWrap';
        wideWrap.className = 'bili-ctrl-wrap';
        wideWrap.innerHTML = `
            <button type="button" id="biliWidescreenBtn" class="bili-ctrl-btn bili-ctrl-icon-btn" title="宽屏模式">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <rect x="2" y="5" width="20" height="14" rx="2"></rect>
                    <polyline points="8 9 5 12 8 15"></polyline>
                    <polyline points="16 9 19 12 16 15"></polyline>
                </svg>
            </button>
        `;
        wideWrap.querySelector('#biliWidescreenBtn').addEventListener('click', toggleWidescreenMode);

        // 移动端点击展开/收起浮窗
        [qualityWrap, speedWrap].forEach((wrap) => {
            const trigger = wrap.querySelector('.bili-ctrl-btn');
            if (trigger) {
                trigger.addEventListener('click', (e) => {
                    e.stopPropagation();
                    const isOpen = wrap.classList.contains('open');
                    document.querySelectorAll('.bili-ctrl-wrap.open').forEach((w) => w.classList.remove('open'));
                    if (!isOpen) wrap.classList.add('open');
                });
            }
        });

        // 按 Bilibili 顺序插入：[清晰度] [倍速] [原音量/设置] [画中画] [宽屏] [原全屏]
        const firstChild = rightBar.firstChild;
        rightBar.insertBefore(speedWrap, firstChild);
        rightBar.insertBefore(qualityWrap, speedWrap);

        const fullBtn = rightBar.querySelector('.dplayer-full');
        if (fullBtn) {
            rightBar.insertBefore(pipWrap, fullBtn);
            rightBar.insertBefore(wideWrap, fullBtn);
        } else {
            rightBar.appendChild(pipWrap);
            rightBar.appendChild(wideWrap);
        }

        // 绑定 HLS 清晰度与视频元数据更新
        renderQualityMenu(hlsInstance, video);
        if (hlsInstance && typeof Hls !== 'undefined') {
            hlsInstance.on(Hls.Events.MANIFEST_PARSED, () => renderQualityMenu(hlsInstance, video));
            hlsInstance.on(Hls.Events.LEVEL_SWITCHED, () => renderQualityMenu(hlsInstance, video));
        }
        if (video) {
            video.addEventListener('loadedmetadata', () => renderQualityMenu(hlsInstance, video));
        }

        // 同步已保存倍速
        const savedSpeed = parseFloat(localStorage.getItem('preferredPlaybackSpeed') || '1');
        if (!Number.isNaN(savedSpeed) && savedSpeed > 0) {
            setPlaybackSpeed(savedSpeed, false);
        }
    }

    document.addEventListener('click', () => {
        document.querySelectorAll('.bili-ctrl-wrap.open').forEach((w) => w.classList.remove('open'));
    });

    window.setPlaybackSpeed = setPlaybackSpeed;
    window.mountBiliPlayerControls = mountBiliPlayerControls;
    window.toggleWidescreenMode = toggleWidescreenMode;
})();
