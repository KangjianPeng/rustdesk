function bindRemoteInput(element, options, { getRect = () => element.getBoundingClientRect(), ignoreLetterbox = false } = {}) {
    const modifiers = e => ({ alt: !!e.altKey, ctrl: !!e.ctrlKey, shift: !!e.shiftKey, meta: !!e.metaKey });
    let buttons = 0, position = { x: 0, y: 0 };
    const keys = new Map();
    const mouse = (mask, e, point = position) => dioxus.send({ kind: "mouse", mask, ...point, ...modifiers(e) });
    const key = (e, down) => dioxus.send({ kind: "key", key: e.key, down, ...modifiers(e) });
    const releaseButtons = () => {
        for (const button of [1, 2, 4, 8, 16]) if (buttons & button) mouse(button << 3 | 2, {});
        buttons = 0;
    };
    const release = () => {
        releaseButtons();
        for (const e of keys.values()) key({ key: e.key }, false);
        keys.clear();
    };
    const outside = (e, rect) => e.clientX < rect.left || e.clientX > rect.left + rect.width
        || e.clientY < rect.top || e.clientY > rect.top + rect.height;
    const updatePosition = (e, rect) => {
        position = { x: (e.clientX - rect.left) / rect.width, y: (e.clientY - rect.top) / rect.height };
    };
    element.addEventListener("pointerdown", e => {
        if (!["mouse", "pen", "touch"].includes(e.pointerType)) return;
        if (ignoreLetterbox && outside(e, getRect())) return;
        e.preventDefault();
        element.focus({ preventScroll: true });
        element.setPointerCapture(e.pointerId);
        updatePosition(e, getRect());
        const button = [1, 4, 2, 8, 16][e.button] || 1;
        buttons |= button;
        mouse(button << 3 | 1, e);
    }, options);
    element.addEventListener("pointermove", e => {
        const rect = getRect();
        if (ignoreLetterbox && !buttons && outside(e, rect)) return;
        updatePosition(e, rect);
        mouse(buttons << 3, e);
    }, options);
    element.addEventListener("pointerup", e => {
        updatePosition(e, getRect());
        const button = [1, 4, 2, 8, 16][e.button] || 1;
        buttons &= ~button;
        mouse(button << 3 | 2, e);
    }, options);
    element.addEventListener("pointercancel", releaseButtons, options);
    element.addEventListener("lostpointercapture", releaseButtons, options);
    element.addEventListener("blur", release, options);
    window.addEventListener("blur", release, options);
    element.addEventListener("contextmenu", e => e.preventDefault(), options);
    element.addEventListener("wheel", e => {
        e.preventDefault();
        const unit = e.deltaMode === 0 ? 40 : 1;
        mouse(3, e, { x: -Math.round(e.deltaX / unit), y: -Math.round(e.deltaY / unit) });
    }, options);
    element.addEventListener("keydown", e => {
        e.preventDefault();
        keys.set(e.code, { key: e.key });
        key(e, true);
    }, options);
    element.addEventListener("keyup", e => {
        e.preventDefault();
        key({ key: keys.get(e.code)?.key || e.key, altKey: e.altKey, ctrlKey: e.ctrlKey, shiftKey: e.shiftKey, metaKey: e.metaKey }, false);
        keys.delete(e.code);
    }, options);
    return release;
}
