// CKEditor 5 with the toolbar of the eraCms PHP Article page (admin/cms.js TinyMCE `toolbar`), loaded by RichTextField.
import { CKEditor } from '@ckeditor/ckeditor5-react';
import {
    AutoLink,
    Bold,
    ClassicEditor,
    DataFilter,
    DataSchema,
    Essentials,
    GeneralHtmlSupport,
    Heading,
    Indent,
    Italic,
    Link,
    List,
    Paragraph,
    Plugin,
    SourceEditing,
    type EditorConfig,
    type HtmlSupportDataSchemaInlineElementDefinition,
    type UpcastElementEvent,
} from 'ckeditor5';
import 'ckeditor5/ckeditor5.css';
import { useEffect, useMemo, useState } from 'react';
import { text, type FieldProps } from './types';

/** `undo redo | styleselect | bold italic | bullist numlist outdent indent | link | code`; PHP's `insertfile` and
 * `pagebreak` have no counterpart here: uploads come with Media, and the sanitizer drops a page break's markup. */
const TOOLBAR = [
    'undo',
    'redo',
    '|',
    'heading',
    '|',
    'bold',
    'italic',
    '|',
    'bulletedList',
    'numberedList',
    'outdent',
    'indent',
    '|',
    'link',
    '|',
    'sourceEditing',
];

/** What the Article sanitizer (ammonia's default allowlist) keeps, so the editor keeps it too, such as the images and tables of
 * texts written with TinyMCE: the toolbar has no button for them, but editing around them no longer drops them. */
const SANITIZER_TAGS =
    /^(a|abbr|acronym|area|article|aside|b|bdi|bdo|blockquote|br|caption|center|cite|code|col|colgroup|data|dd|del|details|dfn|div|dl|dt|em|figcaption|figure|footer|h[1-6]|header|hgroup|hr|i|img|ins|kbd|li|map|mark|nav|ol|p|pre|q|rp|rt|rtc|ruby|s|samp|small|span|strike|strong|sub|summary|sup|table|tbody|td|th|thead|time|tr|tt|u|ul|var|wbr)$/;
const SANITIZER_ATTRIBUTES: Record<string, string[]> = {
    a: ['hreflang'],
    bdo: ['dir'],
    col: ['align', 'char', 'charoff', 'span'],
    colgroup: ['align', 'char', 'charoff', 'span'],
    del: ['datetime'],
    hr: ['align', 'size', 'width'],
    img: ['align', 'alt', 'height', 'width'],
    ins: ['datetime'],
    ol: ['start'],
    table: ['align', 'char', 'charoff', 'summary'],
    tbody: ['align', 'char', 'charoff'],
    td: ['align', 'char', 'charoff', 'colspan', 'headers', 'rowspan'],
    th: ['align', 'char', 'charoff', 'colspan', 'headers', 'rowspan', 'scope'],
    thead: ['align', 'char', 'charoff'],
    tr: ['align', 'char', 'charoff'],
};
/** The attributes the sanitizer keeps only with a SANITIZER_URL value. */
const SANITIZER_URL_ATTRIBUTES: Record<string, string> = {
    a: 'href',
    blockquote: 'cite',
    del: 'cite',
    img: 'src',
    ins: 'cite',
    q: 'cite',
};
const SANITIZER_URL_SCHEMES = [
    'bitcoin',
    'ftp',
    'ftps',
    'geo',
    'http',
    'https',
    'im',
    'irc',
    'ircs',
    'magnet',
    'mailto',
    'mms',
    'mx',
    'news',
    'nntp',
    'openpgp4fpr',
    'sip',
    'sms',
    'smsto',
    'ssh',
    'tel',
    'url',
    'webcal',
    'wtai',
    'xmpp',
];
/** A URL the sanitizer keeps: one of its schemes, or none (a relative URL). Like the URL parser it uses, this skips the
 * leading spaces and control characters and the tabs and newlines inside, so `java\tscript:` is a scheme too. It does not
 * parse the rest: a malformed URL with an allowed scheme, such as `https://exa mple.com`, is left to the sanitizer. */
const SANITIZER_URL = new RegExp(
    `^[\\x00-\\x20]*(?![\\x00-\\x20])(?:(?:${SANITIZER_URL_SCHEMES.map((scheme) => scheme.split('').join('[\\t\\n\\r]*')).join('|')})[\\t\\n\\r]*:|(?![a-z][a-z0-9+.\\-\\t\\n\\r]*:))`,
    'i',
);
const HTML_SUPPORT = {
    allow: [
        { name: SANITIZER_TAGS, attributes: ['lang', 'title'] },
        ...Object.entries(SANITIZER_ATTRIBUTES).map(([name, attributes]) => ({ name, attributes })),
        ...Object.entries(SANITIZER_URL_ATTRIBUTES).map(([name, key]) => ({
            name,
            attributes: [{ key, value: SANITIZER_URL }],
        })),
    ],
};

/** The sanitizer's elements General HTML Support has no definition for (`br` is the Enter plugin's soft break). Inside a ruby
 * its annotations wrap inside it: a lower priority wraps outer. */
const INLINE_ELEMENTS: (HtmlSupportDataSchemaInlineElementDefinition & { view: string })[] = [
    { view: 'ruby', model: 'htmlRuby', priority: 7 },
    { view: 'rtc', model: 'htmlRtc', priority: 8 },
    { view: 'rt', model: 'htmlRt', priority: 9 },
    { view: 'rp', model: 'htmlRp', priority: 9 },
    { view: 'data', model: 'htmlData' },
    { view: 'strike', model: 'htmlStrike' },
    ...['wbr', 'map', 'area'].map((view) => ({
        view,
        model: `html${view[0].toUpperCase()}${view.slice(1)}`,
        isObject: true,
        modelSchema: { inheritAllFrom: '$inlineObject' },
    })),
];

/** Completes General HTML Support with INLINE_ELEMENTS, and keeps the Link plugin, which reads `href` before General HTML
 * Support does, from taking a URL the sanitizer drops. */
class SanitizerHtml extends Plugin {
    static get requires() {
        return [GeneralHtmlSupport];
    }

    init() {
        const schema = this.editor.plugins.get(DataSchema);
        const filter = this.editor.plugins.get(DataFilter);
        for (const definition of INLINE_ELEMENTS) {
            schema.registerInlineElement(definition);
            // The htmlSupport configuration was applied before this definition existed.
            filter.allowElement(definition.view);
        }

        this.editor.conversion.for('upcast').add((dispatcher) =>
            dispatcher.on<UpcastElementEvent>(
                'element:a',
                (_event, data, conversionApi) => {
                    const href = data.viewItem.getAttribute('href');
                    if (href !== undefined && !SANITIZER_URL.test(href)) {
                        conversionApi.consumable.consume(data.viewItem, { attributes: ['href'] });
                    }
                },
                { priority: 'highest' },
            ),
        );
    }
}

const PLUGINS = [
    Essentials,
    Paragraph,
    Heading,
    Bold,
    Italic,
    List,
    Indent,
    Link,
    AutoLink,
    SourceEditing,
    GeneralHtmlSupport,
    SanitizerHtml,
];

export default function RichTextEditor({
    id,
    labelId,
    label,
    value,
    onChange,
    required,
    invalid,
    errorId,
}: FieldProps) {
    const [editor, setEditor] = useState<ClassicEditor | null>(null);
    // The editor reads its configuration once, when it is created.
    const config = useMemo<EditorConfig>(
        () => ({
            licenseKey: 'GPL',
            plugins: PLUGINS,
            toolbar: { items: TOOLBAR, shouldNotGroupWhenFull: true },
            htmlSupport: HTML_SUPPORT,
            root: { label },
        }),
        [label],
    );

    // The editing area stands for the field: it carries the field id, so the page can focus it on an error.
    useEffect(() => {
        if (!editor) return;
        editor.editing.view.change((writer) => {
            const root = editor.editing.view.document.getRoot();
            if (!root) return;
            writer.setAttribute('id', id, root);
            writer.setAttribute('aria-required', String(required), root);
            writer.setAttribute('aria-invalid', String(invalid), root);
            if (errorId) writer.setAttribute('aria-describedby', errorId, root);
            else writer.removeAttribute('aria-describedby', root);
        });
    }, [editor, id, required, invalid, errorId]);

    // Source mode holds its edits in a textarea until the editor data is read: hand them to the editor as the form is
    // submitted, before the page's own submit handler (React's, on the document root) posts the values. The editor then
    // reports them through onChange only when they changed, so a field nobody edited is posted as it was loaded.
    useEffect(() => {
        const form = editor?.ui.element?.closest('form');
        if (!editor || !form) return;
        const sourceEditing = editor.plugins.get(SourceEditing);
        const keepSourceEdits = () => {
            if (sourceEditing.isSourceEditingMode) sourceEditing.updateEditorData();
        };
        form.addEventListener('submit', keepSourceEdits);
        return () => form.removeEventListener('submit', keepSourceEdits);
    }, [editor]);

    // As in PHP, the field label is not a `<label for>` target: a click on it focuses the editor.
    useEffect(() => {
        const caption = document.getElementById(labelId);
        if (!editor || !caption) return;
        const focus = () => editor.editing.view.focus();
        caption.addEventListener('click', focus);
        return () => caption.removeEventListener('click', focus);
    }, [editor, labelId]);

    return (
        <CKEditor
            editor={ClassicEditor}
            config={config}
            data={text(value)}
            onReady={setEditor}
            onAfterDestroy={() => setEditor(null)}
            onChange={(_event, changed) => onChange(changed.getData())}
        />
    );
}
