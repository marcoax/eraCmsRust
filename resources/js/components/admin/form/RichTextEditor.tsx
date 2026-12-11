// CKEditor 5 with the toolbar of the eraCms PHP Article page (admin/cms.js TinyMCE `toolbar`), loaded by RichTextField.
import { CKEditor } from '@ckeditor/ckeditor5-react';
import {
    AlignmentEditing,
    AutoLink,
    BlockQuote,
    Bold,
    ClassicEditor,
    Code,
    DataFilter,
    DataSchema,
    Essentials,
    GeneralHtmlSupport,
    Heading,
    HtmlDataProcessor,
    Indent,
    IndentBlock,
    Italic,
    Link,
    List,
    PageBreak,
    Paragraph,
    Plugin,
    SourceEditing,
    Strikethrough,
    Subscript,
    Superscript,
    Underline,
    addMenuToDropdown,
    createDropdown,
    type DropdownMenuDefinition,
    type Editor,
    type EditorConfig,
    type HtmlSupportDataSchemaInlineElementDefinition,
    type ModelElement,
    type UpcastElementEvent,
    type ViewDocumentFragment,
    type ViewElement,
} from 'ckeditor5';
import 'ckeditor5/ckeditor5.css';
import { useEffect, useMemo, useState } from 'react';
import { text, type FieldProps } from './types';

/** `undo redo | styleselect | bold italic | bullist numlist outdent indent | link | code | pagebreak`; PHP's `insertfile` has
 * no counterpart here: uploads come with Media. */
const TOOLBAR = [
    'undo',
    'redo',
    '|',
    'formats',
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
    '|',
    'pageBreak',
];
const TEXT_ALIGNMENT = /^(left|center|right|justify)$/i;
const ALIGNABLE_TEXT_BLOCKS = /^(p|h[1-6]|div|pre)$/;

type Format = { label: string; apply: (editor: Editor) => void };
const command = (name: string, value?: string) => (editor: Editor) => {
    editor.execute(name, value === undefined ? undefined : { value });
};

const alignLeft = ({ model }: Editor) =>
    model.change((writer) => {
        for (const selected of model.document.selection.getSelectedBlocks()) {
            if (model.schema.checkAttribute(selected, 'alignment')) {
                writer.setAttribute('alignment', 'left', selected);
            }
        }
    });

/** Turns the selected blocks into the General HTML Support block of `model`, for the formats with no feature of their own. */
const block = (model: string) => (editor: Editor) =>
    editor.model.change((writer) => {
        for (const selected of editor.model.document.selection.getSelectedBlocks()) {
            if (selected.name !== model && editor.model.schema.checkChild(selected.parent as ModelElement, model)) {
                writer.rename(selected, model);
            }
        }
    });

/** TinyMCE 4's default `style_formats`, the menu of the PHP toolbar's `styleselect`, with its labels and order. */
const FORMATS: { menu: string; items: Record<string, Format> }[] = [
    {
        menu: 'Headings',
        items: Object.fromEntries(
            [1, 2, 3, 4, 5, 6].map((level) => [
                `h${level}`,
                { label: `Heading ${level}`, apply: command('heading', `heading${level}`) },
            ]),
        ),
    },
    {
        menu: 'Inline',
        items: {
            bold: { label: 'Bold', apply: command('bold') },
            italic: { label: 'Italic', apply: command('italic') },
            underline: { label: 'Underline', apply: command('underline') },
            strikethrough: { label: 'Strikethrough', apply: command('strikethrough') },
            superscript: { label: 'Superscript', apply: command('superscript') },
            subscript: { label: 'Subscript', apply: command('subscript') },
            code: { label: 'Code', apply: command('code') },
        },
    },
    {
        menu: 'Blocks',
        items: {
            p: { label: 'Paragraph', apply: command('paragraph') },
            blockquote: { label: 'Blockquote', apply: command('blockQuote') },
            div: { label: 'Div', apply: block('htmlDivParagraph') },
            pre: { label: 'Pre', apply: block('htmlPre') },
        },
    },
    {
        menu: 'Alignment',
        items: {
            alignleft: { label: 'Left', apply: alignLeft },
            aligncenter: { label: 'Center', apply: command('alignment', 'center') },
            alignright: { label: 'Right', apply: command('alignment', 'right') },
            alignjustify: { label: 'Justify', apply: command('alignment', 'justify') },
        },
    },
];
const FORMAT_BY_ID: Record<string, Format> = Object.assign({}, ...FORMATS.map((group) => group.items));
const FORMATS_MENU: DropdownMenuDefinition = FORMATS.map(({ menu, items }) => ({
    id: menu,
    menu,
    children: Object.entries(items).map(([id, { label }]) => ({ id, label })),
}));

/** The toolbar's `formats` dropdown, PHP's `styleselect`: one nested menu per group of FORMATS. */
class Formats extends Plugin {
    static get requires() {
        return [Heading, Underline, Strikethrough, Superscript, Subscript, Code, BlockQuote, AlignmentEditing];
    }

    init() {
        const editor = this.editor;
        // TinyMCE stores left explicitly. Limit conversion to text blocks so General HTML Support can keep list item styles
        // on the <li> itself and blockquote styles on the quote.
        editor.conversion.for('upcast').attributeToAttribute({
            view: { name: ALIGNABLE_TEXT_BLOCKS, styles: { 'text-align': TEXT_ALIGNMENT } },
            model: {
                key: 'alignment',
                value: (element: ViewElement) => element.getStyle('text-align')?.toLowerCase(),
            },
        });
        editor.conversion.for('upcast').attributeToAttribute({
            view: { key: 'align', value: /^(center|right|justify)$/ },
            model: { key: 'alignment', value: (element: ViewElement) => element.getAttribute('align') },
        });
        editor.conversion.for('downcast').attributeToAttribute({
            model: 'alignment',
            view: (alignment) =>
                typeof alignment === 'string' ? { key: 'style', value: { 'text-align': alignment } } : null,
        });
        editor.ui.componentFactory.add('formats', (locale) => {
            const dropdown = createDropdown(locale);
            dropdown.buttonView.set({ label: 'Formats', withText: true, tooltip: true });
            addMenuToDropdown(dropdown, editor.ui.view.body, FORMATS_MENU, { ariaLabel: 'Formats' });
            dropdown.on('execute', (event) => {
                const { id } = event.source as unknown as { id: string };
                FORMAT_BY_ID[id]?.apply(editor);
                editor.editing.view.focus();
            });
            return dropdown;
        });
    }
}

/** TinyMCE's indent step: `padding-left` in steps of 30px, where CKEditor writes `margin-left`. */
const INDENT_STEP = { offset: 30, unit: 'px' };
const INDENTED_BLOCKS = ['paragraph', 'heading1', 'heading2', 'heading3', 'heading4', 'heading5', 'heading6'];
const PADDING_LEFT = /^\d+px$/i;

class PaddingIndent extends Plugin {
    static get requires() {
        return [IndentBlock];
    }

    init() {
        const { conversion } = this.editor;
        for (const name of INDENTED_BLOCKS) {
            conversion.for('downcast').attributeToAttribute({
                model: { name, key: 'blockIndent' },
                view: (indent: string) => ({ key: 'style', value: { 'padding-left': indent } }),
                converterPriority: 'high',
            });
        }
        conversion.for('upcast').attributeToAttribute({
            view: { name: /^(p|h[1-6])$/, styles: { 'padding-left': PADDING_LEFT } },
            model: {
                key: 'blockIndent',
                value: (viewElement: ViewElement) => viewElement.getStyle('padding-left'),
            },
        });
    }
}

/** The page break as eraCms PHP stores it and the website splits the page on, alone or in the paragraph TinyMCE wrapped it in. */
const PAGE_BREAK = '<!-- pagebreak -->';
const STORED_PAGE_BREAK = /<p>\s*<!-- pagebreak -->\s*<\/p>|<!-- pagebreak -->/g;
/** What CKEditor's PageBreak reads and writes. */
const EDITOR_PAGE_BREAK =
    '<div class="page-break" style="page-break-after:always;"><span style="display:none;">&nbsp;</span></div>';

class PageBreakComment extends HtmlDataProcessor {
    override toView(data: string): ViewDocumentFragment {
        return super.toView(data.replace(STORED_PAGE_BREAK, EDITOR_PAGE_BREAK));
    }

    override toData(fragment: ViewDocumentFragment): string {
        return super.toData(fragment).replaceAll(EDITOR_PAGE_BREAK, PAGE_BREAK);
    }
}

/** Swaps the data processor before the other plugins register their raw content on it. */
class StoredPageBreak extends Plugin {
    static get requires() {
        return [PageBreak];
    }

    constructor(editor: Editor) {
        super(editor);
        editor.data.processor = new PageBreakComment(editor.data.viewDocument);
    }
}

/** What the rich text sanitizer (src/models/translated_text/rich_text.rs: ammonia's default allowlist, with the alignment, indent and page
 * break above) keeps, so the editor keeps it too, such as the images and tables of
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
        // Keep toolbar styles on elements without native alignment or block indent support, such as a blockquote.
        {
            name: /^(p|h[1-6]|div|blockquote|pre|li)$/,
            styles: { 'text-align': TEXT_ALIGNMENT, 'padding-left': PADDING_LEFT },
        },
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
    StoredPageBreak,
    Essentials,
    Paragraph,
    Bold,
    Italic,
    Formats,
    List,
    Indent,
    PaddingIndent,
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
            // Formats registers the converters for these styles.
            alignment: { options: [] },
            htmlSupport: HTML_SUPPORT,
            heading: {
                options: [
                    { model: 'paragraph', title: 'Paragraph', class: '' },
                    ...([1, 2, 3, 4, 5, 6] as const).map((level) => ({
                        model: `heading${level}` as const,
                        view: `h${level}`,
                        title: `Heading ${level}`,
                        class: '',
                    })),
                ],
            },
            indentBlock: INDENT_STEP,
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
