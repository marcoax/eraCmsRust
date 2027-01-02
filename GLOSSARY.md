# eraCmsRust

The vocabulary of eraCmsRust. A term is added when it enters scope.

## Installation

**Installation Profile**:
The set of initial records an installation starts with, chosen by whoever installs it: Skeleton or Dummy. No profile holds an account: the First Administrator is always created separately.
_Avoid_: Preset, starter, demo mode

**Skeleton**:
The Installation Profile every site starts from: the built-in roles, the Countries, the Domain Values and Settings its features read, and one Home Article, not Published.
_Avoid_: Minimal install, empty install, default data

**Dummy**:
The Installation Profile that extends Skeleton with connected sample content, for trying the features out. It fills in and publishes that same Home Article.
_Avoid_: Demo, sample site, test data

## Access

**Admin User**:
An operator of the administration interface, an identity separate from any website user, with its own credentials and its own session.
_Avoid_: Admin, backend user, User (alone)

**Profile**:
An Admin User's own record, opened by that same Admin User. Everyone may edit their own, whatever their role, but only who manages the Admin Users may change its roles.
_Avoid_: Account, personal data, my account

**First Administrator**:
The initial Admin User of a new installation, created explicitly by whoever installs it, with the `su` role and credentials chosen at that moment. It exists only while no other Admin User does.
_Avoid_: Default administrator, seeded administrator

**Impersonation**:
A superuser's temporary use of the admin as another Admin User, with exactly that person's permissions, until they return to their own identity or the session ends. The superuser is the impersonator. Superusers and inactive Admin Users cannot be impersonated.
_Avoid_: Login as, user switching

**Password Policy**:
The single criterion every password must satisfy, wherever it is set. An installation may raise its minimum length, never below ten characters.
_Avoid_: Password regex, password rules

**Admin Path**:
The installation-specific URL prefix through which the administration interface, including its login, is reached.
_Avoid_: Admin URL, backend path

## Content

**Article**:
A page of website content, always carrying its text in the Primary Locale and optionally in each Secondary Locale. An Article may sit under another Article, forming a hierarchy without cycles; an Article with children cannot be deleted. Its public address joins the slugs from its root Article down to it, in one Website Locale; siblings, and root Articles among themselves, never share a slug.
_Avoid_: Page, post

**Published**:
The state of an Article an operator has made active, and so visible on the website. There is no publication date: an Article is Published or not. A News is Published when it is active and its publication date, if it has one, has been reached. In a Website Locale, either one shows only with an Available Translation.
_Avoid_: Active, online, visible

**Copy**:
A new record made from an existing one, with the same values and the same text in every Website Locale, and from then on independent of it. It starts without a slug and without Attached Media, and never takes the original's children. The copy of a Published Article is Published too, but has no address on the website until it gets a slug.
_Avoid_: Duplicate, clone, replica

## Media

**Attached Media**:
An uploaded file attached to at most one content at a time, added while editing it. Replacing it, clearing it or deleting the content only removes the reference: the file stays.
_Avoid_: Linked media, related media, attachment (alone)

**Gallery Media**:
An image or document owned by exactly one content, uploaded into that content's image gallery or document list. It never moves to another content, and deleting the content deletes it, file included.
_Avoid_: Attached Media (a single file the content only refers to), gallery item, media (alone)

## Website

**Home**:
The website's entry page in a Website Locale, showing the one root Article whose slug in that locale is `home`. While that Article is missing, not Published, or has no text in that locale, the entry page shows a "coming soon" notice instead.
_Avoid_: Homepage, landing, index

**Navigation Menu Type**:
The layout of the website navigation selected by the `MENU_TYPE` Setting. All types use the same Articles.

**Default Menu**:
Top-level entries in the bar with a floating panel for children. On phones a button opens the list and children expand in place.

**Slide Menu**:
A button opens a side drawer at every screen width. Children expand in place.

**Fullscreen Menu**:
A button in the bar opens a panel that covers the whole screen and lists the Articles an operator put in the menu, each with its children.
_Avoid_: Overlay menu, takeover menu, hamburger

## Locales

**Label**:
A text of the interface written by whoever develops the application, never by an operator: a button, a notice, an error message. It exists in every locale the interface can be shown in.
_Avoid_: String, translation, text

**Website Locale**:
A language the website is offered in to its visitors. The repository declares the languages, marking them active in `resources/languages.json`; an installation chooses the Primary Locale among them and whether the website is multilingual. When it is, every active language is a Website Locale and every address of the website carries its own; when it is not, the Primary Locale is the only one.
_Avoid_: Site language, supported language

**Available Translation**:
The text of a record in one Website Locale, with a title that is not blank. Another language never takes its place, and it can lack a slug: the record then has no address in that locale.
_Avoid_: Valid translation, complete translation

**Primary Locale**:
The Website Locale every Article always has its text in, and the one the root of the website leads to.
_Avoid_: Default locale, main language

**Secondary Locale**:
Any Website Locale other than the Primary Locale. An Article's text in a Secondary Locale is optional: where it is missing, the Article does not exist in that locale.
_Avoid_: Extra language, non-default locale, translation language

**Admin Locale**:
The language the administration interface is shown in to an Admin User, chosen for each one among the two-letter codes in `resources/languages.json` with an [admin Label catalog](docs/installation.md#adding-an-admin-locale). It is independent of the Website Locales: content in the administration is always led by the Primary Locale, whoever is looking.
_Avoid_: Backend language, user locale

## Administration

**Admin Section**:
The part of the administration interface devoted to one kind of record: its list and its form, the form opening as a page or as a modal depending on the section.
_Avoid_: Module, section (alone), CRUD

**Dashboard Group**:
A set of Admin Sections under a common label, such as Cms or Communications, declared once with the label and whether its Sidebar Group starts closed.
_Avoid_: Category, section group

**Sidebar Group**:
An expandable menu in the admin sidebar that gathers links to Admin Sections under a common label, such as Cms.
_Avoid_: Parent section

**Nested Admin Section**:
An Admin Section linked from the sidebar menus of one or more other Admin Sections. In a Sidebar Group, its link follows the parent link at the same level, as Socials and Metrics follow Pages in Cms.
_Avoid_: Submodel, child model

**Tool Menu**:
The menu of the administration interface that gathers the Admin Sections devoted to configuring the installation rather than to its content, in a fixed order.
_Avoid_: Settings menu, tech menu, admin tools

**Field Kind**:
A kind of field an admin form can show, such as plain text, rich text, the parent tree, a checkbox, or the sort position, reusable in every Admin Section.
_Avoid_: Input type, widget, data type

**Column Kind**:
A kind of column an admin list can show, such as text, a publish toggle, an editable sort position, an image, a colour, or a related record's title, reusable in every Admin Section.
_Avoid_: List field type, cell type

**Domain**:
A named list of Domain Values, such as `template`, from which a record picks one value of a given kind. Its name is all it has: a Domain exists as long as at least one Domain Value carries that name.
_Avoid_: Lookup, enum, option list, domain (as a word for organising code)

**Domain Value**:
One entry of a Domain: a title in each Website Locale, the value a record stores when it picks it, a sort position within its Domain, and a Published state. Only Published Domain Values can be picked.
_Avoid_: Domain item, option, lookup value

**Example**:
The showcase of the administration interface: a record with no page on the website, whose form carries one field of every Field Kind. A new Field Kind enters Example in the same change that introduces it. An Example can always be deleted.
_Avoid_: Demo, sample, kitchen sink
