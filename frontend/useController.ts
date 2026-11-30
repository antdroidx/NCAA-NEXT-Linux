import { useEffect } from "react";

export function useController() {
  useEffect(() => {
    let frame = 0; let previous = 0; let held = false;
    function poll(time: number) {
      const pad = navigator.getGamepads?.().find(p => p?.connected);
      if (pad) {
        const controls = Array.from(document.querySelectorAll<HTMLElement>(
          'button:not(:disabled), input:not(:disabled), select:not(:disabled), summary, a[href]'
        )).filter(el => el.getClientRects().length > 0 && !el.closest('[inert]'));
        const active = controls.indexOf(document.activeElement as HTMLElement);
        const direction = pad.buttons[13]?.pressed || pad.buttons[15]?.pressed || pad.axes[1] > .65 || pad.axes[0] > .65 ? 1
          : pad.buttons[12]?.pressed || pad.buttons[14]?.pressed || pad.axes[1] < -.65 || pad.axes[0] < -.65 ? -1 : 0;
        if (direction && time - previous > 220 && controls.length) {
          controls[(active + direction + controls.length) % controls.length].focus(); previous = time;
        }
        if (pad.buttons[0]?.pressed && !held) (document.activeElement as HTMLElement)?.click();
        held = !!pad.buttons[0]?.pressed;
      }
      frame = requestAnimationFrame(poll);
    }
    frame = requestAnimationFrame(poll);
    return () => cancelAnimationFrame(frame);
  }, []);
}
