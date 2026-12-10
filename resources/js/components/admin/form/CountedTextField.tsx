// Port of eraCmsPhp resources/js/components/BaseComponent/SeoInputComponent.vue and SeoTextComponent.vue with
// SeoCharsCounter.vue and composable/useCharsCounter.js: text counted against a recommended length, a warning only.
import { useTranslation } from 'react-i18next';
import { useAdminTooltip } from '../AdminTooltip';
import { controlAttributes, text, type FieldProps } from './types';

type Level = 'empty' | 'short' | 'ok' | 'over';

const BAR_COLOR: Record<Level, string> = { empty: '', short: 'bg-warning', ok: 'bg-primary', over: 'bg-destructive' };
const TEXTAREA_CLEAR_CLASS =
    'flex size-11 cursor-pointer items-center justify-center rounded-md border border-input bg-muted text-muted-foreground transition-colors hover:border-primary hover:bg-accent hover:text-primary focus-visible:outline-2 focus-visible:outline-ring sm:size-8';

const counter = (count: number, max: number) => `${count} / ${max}`;

/** `short` under half the recommended length, `over` past it. */
function levelOf(count: number, max: number): Level {
    if (count === 0) return 'empty';
    if (count > max) return 'over';
    return count < max / 2 ? 'short' : 'ok';
}

export default function CountedTextField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const { triggerProps, tooltip } = useAdminTooltip(t('form.clear'), false);
    const { recommendedLength: max = 0, lines, hint } = props.field;
    const value = text(props.value);
    const count = value.length;
    const level = levelOf(count, max);
    const hintId = `${props.id}-hint`;
    const attributes = {
        className: 'form-control',
        autoComplete: 'off',
        ...controlAttributes(props),
        'aria-describedby': [hintId, props.errorId].filter(Boolean).join(' '),
        value,
    };
    const clear = (className: string) => (
        <button
            type="button"
            className={className}
            aria-label={t('form.clear')}
            {...triggerProps}
            onClick={() => props.onChange(null)}
        >
            <i className="fas fa-eraser" aria-hidden="true" />
        </button>
    );

    return (
        <div className="col-auto">
            {lines ? (
                <textarea rows={lines} {...attributes} onChange={(event) => props.onChange(event.target.value)} />
            ) : (
                <div className="input-group">
                    <input type="text" {...attributes} onChange={(event) => props.onChange(event.target.value)} />
                    {clear('input-group-text')}
                </div>
            )}
            <div className="mt-1.5 flex flex-col gap-1.5">
                <div className="h-[3px] overflow-hidden rounded-full bg-input" aria-hidden="true">
                    <div
                        className={`seo-counter-bar h-full rounded-full transition-[width] ${BAR_COLOR[level]}`}
                        data-level={level}
                        style={{ width: `${Math.min(100, (count / max) * 100)}%` }}
                    />
                </div>
                <div className="flex items-start justify-between gap-3 text-xs text-muted-foreground">
                    <p id={hintId} className="m-0 min-w-0">
                        {hint && t(hint as 'form.save')}
                    </p>
                    <div className="flex shrink-0 items-center gap-2">
                        <span
                            className={`seo-counter font-mono tabular-nums${level === 'over' ? ' text-destructive' : ''}`}
                        >
                            {counter(count, max)}
                        </span>
                        {lines ? clear(TEXTAREA_CLEAR_CLASS) : null}
                    </div>
                </div>
            </div>
            {tooltip}
        </div>
    );
}
