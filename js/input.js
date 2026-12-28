// Keyboard, mouse and touch, turned into a few plain numbers for the game to read.
(() => {
const I = LA.input = { move: [0, 0], look: [0, 0], sprint: false, crouch: false, jump: false, zoom: false, use: false, sens: 1, invert: false, live: false, locked: false, canLock: true, on: {} };
const down = new Set(), KEY = { KeyW: 'up', ArrowUp: 'up', KeyS: 'down', ArrowDown: 'down', KeyA: 'left', KeyD: 'right', ArrowLeft: 'tl', ArrowRight: 'tr', ShiftLeft: 'run', ShiftRight: 'run', Space: 'jump', KeyE: 'use', Enter: 'use', KeyZ: 'zoom' }, TAP = { KeyC: 'crouch', KeyF: 'flare', KeyM: 'map', Tab: 'map', KeyH: 'help', KeyP: 'pause', Escape: 'pause' };
let canvas, drag = null; const fire = (n, ...a) => I.on[n] && I.on[n](...a);
addEventListener('keydown', e => {
  if (e.metaKey || e.ctrlKey || e.altKey) return; if (/^(INPUT|SELECT|TEXTAREA)$/.test(e.target.tagName) || (!I.live && e.target.tagName === 'BUTTON')) { if (e.code !== 'Escape') return; }
  if (I.live && (KEY[e.code] || TAP[e.code])) e.preventDefault(); if (e.repeat) return; if (KEY[e.code]) down.add(KEY[e.code]); if (TAP[e.code]) fire(TAP[e.code]); fire('any', e.code);
});
addEventListener('keyup', e => { if (KEY[e.code]) down.delete(KEY[e.code]); if (e.code === 'KeyF') fire('throw'); }); addEventListener('blur', () => I.clear());
I.clear = () => { down.clear(); drag = null; stick = null; I.stickAt = [0, 0]; I.mouseZoom = false; touchHeld.clear(); fire('calm'); };
let stick = null, lookT = null; const touchHeld = I.held = new Set(); I.stickAt = [0, 0];
const turn = (dx, dy, k) => { if (Math.abs(dx) > 400 || Math.abs(dy) > 400) return; I.look[0] += dx * k * I.sens; I.look[1] += dy * k * I.sens * (I.invert ? -1 : 1); };
I.start = cv => {
  canvas = cv; cv.addEventListener('contextmenu', e => e.preventDefault());
  cv.addEventListener('mousedown', e => { if (!I.live) return; cv.focus({ preventScroll: true }); if (e.button === 2) I.mouseZoom = true; if (e.button === 0) { if (!I.locked && I.canLock) I.lock(); else if (!I.locked) drag = [e.clientX, e.clientY]; } });
  addEventListener('mouseup', e => { if (e.button === 2) I.mouseZoom = false; if (e.button === 0) drag = null; });
  addEventListener('mousemove', e => { if (!I.live) return; if (I.locked) turn(e.movementX, e.movementY, .0021); else if (!I.canLock && drag) { turn(e.clientX - drag[0], e.clientY - drag[1], .0042); drag = [e.clientX, e.clientY]; } });
  document.addEventListener('pointerlockchange', () => { const was = I.locked; I.locked = document.pointerLockElement === canvas; if (was && !I.locked) fire('unlocked'); });
  // phones: left thumb walks, right thumb looks
  cv.addEventListener('touchstart', e => { if (!I.live) return; e.preventDefault(); for (const t of e.changedTouches) { if (t.clientX < innerWidth * .42 && !stick) { stick = { id: t.identifier, x: t.clientX, y: t.clientY }; I.stickAt = [0, 0]; fire('stick', stick, [0, 0]); } else if (!lookT) lookT = { id: t.identifier, x: t.clientX, y: t.clientY }; } }, { passive: false });
  cv.addEventListener('touchmove', e => { if (!I.live) return; e.preventDefault(); for (const t of e.changedTouches) { if (stick && t.identifier === stick.id) { let x = (t.clientX - stick.x) / 56, y = (t.clientY - stick.y) / 56; const l = Math.hypot(x, y); if (l > 1) { x /= l; y /= l; } I.stickAt = [x, -y]; fire('stick', stick, [x, y]); } else if (lookT && t.identifier === lookT.id) { turn(t.clientX - lookT.x, t.clientY - lookT.y, .0052); lookT.x = t.clientX; lookT.y = t.clientY; } } }, { passive: false });
  const end = e => { for (const t of e.changedTouches) { if (stick && t.identifier === stick.id) { stick = null; I.stickAt = [0, 0]; fire('stick', null); } if (lookT && t.identifier === lookT.id) lookT = null; } }; cv.addEventListener('touchend', end); cv.addEventListener('touchcancel', end);
};
/** Ask for the mouse. Some pages refuse; then you hold the button and drag to look. */
I.lock = async () => { if (LA.phone || I.locked || !I.canLock) return; if (!canvas.requestPointerLock) { I.canLock = false; fire('nolock'); return; } try { await canvas.requestPointerLock(); I.fails = 0; } catch (e) { if (e && e.name === 'SecurityError' && /exit|user/i.test(e.message)) return; I.fails = (I.fails || 0) + 1; if (I.fails > 1 || /sandbox|permission|allow/i.test(e && e.message)) { I.canLock = false; fire('nolock'); } } };
I.unlock = () => { if (document.pointerLockElement) document.exitPointerLock(); };
/** Read once a frame. */
I.read = dt => {
  const d = k => down.has(k) ? 1 : 0; I.move = [clampOne(d('right') - d('left') + I.stickAt[0]), clampOne(d('up') - d('down') + I.stickAt[1])]; I.sprint = !!d('run') || touchHeld.has('run'); I.jump = !!d('jump') || touchHeld.has('jump'); I.use = !!d('use') || touchHeld.has('use'); I.zoom = !!d('zoom') || !!I.mouseZoom || touchHeld.has('zoom');
  if (I.sprint && (I.move[0] || I.move[1])) I.crouch = false; I.look[0] += (d('tr') - d('tl')) * 1.9 * dt; const o = I.look; I.look = [0, 0]; return o;
};
const clampOne = v => LA.clamp(v, -1, 1);
})();
