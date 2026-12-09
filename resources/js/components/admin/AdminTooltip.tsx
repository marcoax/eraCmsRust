// Port of eraCmsPhp resources/js/components/admin/AdminTooltip.vue and ui/tooltip/TooltipContent.vue, on the right side only.
import { useRef, useState, type FocusEvent, type PointerEvent } from 'react';
import { createPortal } from 'react-dom';

const DELAY_MS = 300;
const SIDE_OFFSET_PX = 4;

type Position = { left: number; top: number };

/**
 * A tooltip beside its trigger: spread `triggerProps` on the trigger and render `tooltip` anywhere.
 * Pointer hover opens it after a delay, keyboard focus at once, as with the reka tooltip of the PHP admin.
 */
export function useAdminTooltip(text: string, disabled: boolean) {
    const [position, setPosition] = useState<Position | null>(null);
    const timer = useRef<number | undefined>(undefined);

    function show(trigger: Element) {
        const rect = trigger.getBoundingClientRect();
        setPosition({ left: rect.right + SIDE_OFFSET_PX, top: rect.top + rect.height / 2 });
    }

    function hide() {
        window.clearTimeout(timer.current);
        setPosition(null);
    }

    const triggerProps = disabled
        ? {}
        : {
              onPointerEnter: (event: PointerEvent<HTMLElement>) => {
                  const trigger = event.currentTarget;
                  timer.current = window.setTimeout(() => show(trigger), DELAY_MS);
              },
              onPointerLeave: hide,
              onFocus: (event: FocusEvent<HTMLElement>) => show(event.currentTarget),
              onBlur: hide,
              onClick: hide,
          };

    const tooltip =
        !disabled &&
        position &&
        createPortal(
            <div
                role="tooltip"
                className="fixed z-[1100] max-w-xs -translate-y-1/2 rounded-md bg-primary px-3 py-1.5 text-xs text-primary-foreground shadow-md"
                style={position}
            >
                {text}
                <span
                    className="absolute top-1/2 right-full -translate-y-1/2 border-y-[5px] border-r-[5px] border-y-transparent border-r-primary"
                    aria-hidden="true"
                />
            </div>,
            document.body,
        );

    return { triggerProps, tooltip };
}
